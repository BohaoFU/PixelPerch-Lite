//! Native glass effect graph. DWM owns all sampling; Rust cannot
//! read pixels here, and there is no timer, manual shader, or extra window.

use std::sync::Mutex;

use windows::Foundation::{IPropertyValue, PropertyValue};
use windows::Graphics::Effects::{IGraphicsEffect, IGraphicsEffect_Impl, IGraphicsEffectSource, IGraphicsEffectSource_Impl};
use windows::UI::Composition::{CompositionBrush, CompositionEffectSourceParameter, Compositor};
use windows::Win32::Foundation::{E_BOUNDS, E_INVALIDARG, E_POINTER};
use windows::Win32::Graphics::Direct2D::{CLSID_D2D1ColorMatrix, CLSID_D2D1GaussianBlur};
use windows::Win32::System::WinRT::Graphics::Direct2D::{
    GRAPHICS_EFFECT_PROPERTY_MAPPING, GRAPHICS_EFFECT_PROPERTY_MAPPING_DIRECT,
    IGraphicsEffectD2D1Interop, IGraphicsEffectD2D1Interop_Impl,
};
use windows::core::{AgileReference, Error, GUID, HSTRING, Interface, PCWSTR, Result, implement};

// d2d1effects.h: not projected by this windows-rs release.
const ALPHA_PREMULTIPLIED: u32 = 1;

pub const CENTER_SIGMA: f32 = 3.0;
pub const RIM_SIGMA: f32 = 25.0;
pub const RIM_WIDTH: f32 = 6.0;

#[derive(Clone, Copy)]
enum Kind {
    Blur(f32),
    Saturation(f32),
}

impl Kind {
    fn props(self) -> &'static [&'static str] {
        match self {
            Self::Blur(_) => &["BlurAmount", "Optimization", "BorderMode"],
            Self::Saturation(_) => &["ColorMatrix", "AlphaMode", "ClampOutput"],
        }
    }
}

#[implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop)]
struct Effect {
    kind: Kind,
    input: AgileReference<IGraphicsEffectSource>,
    name: Mutex<HSTRING>,
}

impl IGraphicsEffectSource_Impl for Effect_Impl {}

impl IGraphicsEffect_Impl for Effect_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok(self.name.lock().unwrap_or_else(|e| e.into_inner()).clone())
    }

    fn SetName(&self, name: &HSTRING) -> Result<()> {
        *self.name.lock().unwrap_or_else(|e| e.into_inner()) = name.clone();
        Ok(())
    }
}

impl IGraphicsEffectD2D1Interop_Impl for Effect_Impl {
    fn GetEffectId(&self) -> Result<GUID> {
        Ok(match self.kind {
            Kind::Blur(_) => CLSID_D2D1GaussianBlur,
            Kind::Saturation(_) => CLSID_D2D1ColorMatrix,
        })
    }

    fn GetNamedPropertyMapping(&self, name: &PCWSTR, index: *mut u32, mapping: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING) -> Result<()> {
        if name.is_null() || index.is_null() || mapping.is_null() {
            return Err(Error::from_hresult(E_POINTER));
        }
        // WinRT supplies a null-terminated property name and writable out
        // pointers. No unknown property is accepted.
        let name = unsafe { name.to_string() }.map_err(|_| Error::from_hresult(E_INVALIDARG))?;
        let slot = self.kind.props().iter().position(|p| p.eq_ignore_ascii_case(&name)).ok_or_else(|| Error::from_hresult(E_INVALIDARG))?;
        unsafe {
            index.write(slot as u32);
            mapping.write(GRAPHICS_EFFECT_PROPERTY_MAPPING_DIRECT);
        }
        Ok(())
    }

    fn GetPropertyCount(&self) -> Result<u32> {
        Ok(self.kind.props().len() as u32)
    }

    fn GetProperty(&self, index: u32) -> Result<IPropertyValue> {
        match (self.kind, index) {
            (Kind::Blur(sigma), 0) => PropertyValue::CreateSingle(sigma)?.cast(),
            (Kind::Blur(_), 1) => PropertyValue::CreateUInt32(1)?.cast(), // balanced
            (Kind::Blur(_), 2) => PropertyValue::CreateUInt32(0)?.cast(), // soft border
            (Kind::Saturation(factor), 0) => PropertyValue::CreateSingleArray(&rec709(factor))?.cast(),
            (Kind::Saturation(_), 1) => PropertyValue::CreateUInt32(ALPHA_PREMULTIPLIED)?.cast(),
            (Kind::Saturation(_), 2) => PropertyValue::CreateBoolean(false)?.cast(),
            _ => Err(Error::from_hresult(E_BOUNDS)),
        }
    }

    fn GetSource(&self, index: u32) -> Result<IGraphicsEffectSource> {
        if index == 0 { self.input.resolve() } else { Err(Error::from_hresult(E_BOUNDS)) }
    }

    fn GetSourceCount(&self) -> Result<u32> {
        Ok(1)
    }
}

fn effect(kind: Kind, input: IGraphicsEffectSource) -> Result<IGraphicsEffect> {
    let input = AgileReference::new(&input)?;
    let name = HSTRING::from(match kind {
        Kind::Blur(_) => "DockBlur",
        Kind::Saturation(_) => "DockSaturationMatrix",
    });
    Ok(Effect { kind, input, name: Mutex::new(name) }.into())
}

// Rec.709 luma. Treat each output channel as a mix of luma and the
// original channel (factor > 1 intentionally increases saturation).
fn rec709(factor: f32) -> [f32; 20] {
    let mut m = [0.0; 20];
    for (i, luma) in [0.2126, 0.7152, 0.0722].into_iter().enumerate() {
        for j in 0..3 {
            m[4 * i + j] = luma * (1.0 - factor) + if i == j { factor } else { 0.0 };
        }
    }
    m[15] = 1.0;
    m
}

/// Windows can reject several distinct steps with the same HRESULT.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failure {
    pub stage: u32,
    pub hresult: i32,
}

pub fn at<T>(stage: u32, r: Result<T>) -> std::result::Result<T, Failure> {
    r.map_err(|e| Failure { stage, hresult: e.code().0 })
}

/// Build once when applying a theme. Tint uses a normal ColorBrush above
/// the effect rather than an extra GPU effect node.
pub fn backdrop(c: &Compositor, input: &CompositionBrush, sigma: f32, saturation: Option<f32>) -> std::result::Result<CompositionBrush, Failure> {
    // 11–17 are center, 21–27 rim: parameter, node, matrix,
    // factory, brush, source binding, final interface.
    let step = if saturation.is_some() { 10 } else { 20 };
    let param = HSTRING::from("DockBackdrop");
    let src = at(step + 1, CompositionEffectSourceParameter::Create(&param))?;
    let blur = at(step + 2, src.cast().and_then(|src| effect(Kind::Blur(sigma), src)))?;
    let result = match saturation {
        Some(s) => at(step + 3, blur.cast().and_then(|src| effect(Kind::Saturation(s), src)))?,
        None => blur,
    };
    let factory = at(step + 4, c.CreateEffectFactory(&result))?;
    let fx = at(step + 5, factory.CreateBrush())?;
    at(step + 6, fx.SetSourceParameter(&param, input))?;
    at(step + 7, fx.cast())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rec709_matrix_preserves_neutrals_and_alpha() {
        let id = rec709(1.0);
        assert_eq!([id[0], id[5], id[10], id[15]], [1.0; 4]);
        assert_eq!(id.iter().filter(|v| **v != 0.0).count(), 4);
        let m = rec709(1.2);
        assert!(m[0] > 1.0 && m[1] < 0.0 && m[9] < 0.0);
        for j in 0..3 {
            assert!((m[j] + m[4 + j] + m[8 + j] - 1.0).abs() < 0.00001);
        }
        assert_eq!([m[3], m[7], m[11], m[15], m[19]], [0.0, 0.0, 0.0, 1.0, 0.0]);
    }
}
