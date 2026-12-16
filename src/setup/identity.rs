//! Keeps the legacy manifest format and allows uninstall to clean the sparse
//! app package/certificate if an earlier PixelPerch version installed them.
use crate::i18n::trf;

use windows::ApplicationModel::Package;
use windows::Management::Deployment::PackageManager;
use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED};
use windows::Win32::Security::Cryptography::{
    CERT_CONTEXT, CERT_FIND_EXISTING, CERT_FIND_SUBJECT_STR_W, CERT_OPEN_STORE_FLAGS, CERT_STORE_OPEN_EXISTING_FLAG, CERT_STORE_PROV_SYSTEM_W,
    CERT_STORE_READONLY_FLAG, CERT_SYSTEM_STORE_LOCAL_MACHINE, CertCloseStore, CertOpenStore, CertCreateCertificateContext, CertDeleteCertificateFromStore,
    CertDuplicateCertificateContext, CertFindCertificateInStore, CertFreeCertificateContext, HCERTSTORE, PKCS_7_ASN_ENCODING, X509_ASN_ENCODING,
};
use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};

use windows::core::{HSTRING, PCWSTR, Result, w};

use crate::log;

const CERTIFICATE: &[u8] = include_bytes!("../../package/pixelperch.cer");
/// As in package\content\AppxManifest.xml.
const NAME: &str = "PixelPerch.Personal";
const PUBLISHER: &str = "CN=PixelPerch Dev";
/// Part of the certificate's subject.
const SUBJECT: PCWSTR = w!("PixelPerch Dev");

/// In front of the name in the manifest, and the two ends it can have.
const NAMED: &[u8] = b"packageName=\"PixelPerch.";
const APP: &[u8; 8] = b"Personal";
const SETUP: &[u8; 8] = b"SetupApp";

/// `program` as one of the package (`app`), or as a setup.
pub fn belonging(program: &[u8], app: bool) -> std::result::Result<Vec<u8>, String> {
    let name = NAMED.len()..NAMED.len() + APP.len();
    let is_name = |w: &[u8]| w.starts_with(NAMED) && w.ends_with(b"\"") && (w[name.clone()] == *APP || w[name.clone()] == *SETUP);
    let places: Vec<usize> = program.windows(name.end + 1).enumerate().filter(|(_, w)| is_name(w)).map(|(i, _)| i + name.start).collect();
    let &[at] = &places[..] else { return Err(trf("This file isn't whole ({} names)", &[&places.len()])) };
    let mut out = program.to_vec();
    out[at..at + APP.len()].copy_from_slice(if app { APP } else { SETUP });
    Ok(out)
}

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Done,
    /// The administrator's question was answered with No.
    Declined,
    Failed(String),
}

struct Store(HCERTSTORE);

impl Store {
    /// The certificates whose packages this PC takes.
    fn open(write: bool) -> Result<Store> {
        let how = CERT_SYSTEM_STORE_LOCAL_MACHINE | CERT_STORE_OPEN_EXISTING_FLAG.0 | if write { 0 } else { CERT_STORE_READONLY_FLAG.0 };
        let name = w!("TrustedPeople");
        unsafe { CertOpenStore(CERT_STORE_PROV_SYSTEM_W, Default::default(), None, CERT_OPEN_STORE_FLAGS(how), Some(name.as_ptr().cast())) }.map(Store)
    }

    fn has_ours(&self) -> bool {
        unsafe {
            let ours = CertCreateCertificateContext(X509_ASN_ENCODING, CERTIFICATE);
            if ours.is_null() {
                return false;
            }
            let found = CertFindCertificateInStore(self.0, X509_ASN_ENCODING | PKCS_7_ASN_ENCODING, 0, CERT_FIND_EXISTING, Some(ours.cast_const().cast()), None);
            let _ = CertFreeCertificateContext(Some(ours));
            let there = !found.is_null();
            if there {
                let _ = CertFreeCertificateContext(Some(found));
            }
            there
        }
    }

    /// Takes every certificate of PixelPerch's out (earlier ones too).
    fn clear(&self) -> Result<()> {
        unsafe {
            let mut last: Option<*const CERT_CONTEXT> = None;
            loop {
                let found = CertFindCertificateInStore(self.0, X509_ASN_ENCODING | PKCS_7_ASN_ENCODING, 0, CERT_FIND_SUBJECT_STR_W, Some(SUBJECT.as_ptr().cast()), last);
                if found.is_null() {
                    return Ok(());
                }
                // Deleting frees what it is given; the search goes on from `found`.
                CertDeleteCertificateFromStore(CertDuplicateCertificateContext(Some(found)))?;
                last = Some(found);
            }
        }
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        let _ = unsafe { CertCloseStore(Some(self.0), 0) };
    }
}

pub fn trusted() -> bool {
    Store::open(false).is_ok_and(|s| s.has_ours())
}

/// As an administrator (`--untrust`), removes the old app certificate.
pub fn untrust() -> Result<()> {
    Store::open(true)?.clear()
}

/// Runs this exe with `arg` as an administrator, and waits for it.
fn as_admin(arg: &str) -> Outcome {
    let Ok(exe) = std::env::current_exe() else { return Outcome::Failed("no path".into()) };
    let (file, args) = (HSTRING::from(exe.as_path()), HSTRING::from(arg));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(args.as_ptr()),
        ..Default::default()
    };
    unsafe {
        if let Err(e) = ShellExecuteExW(&mut info) {
            return if e.code() == ERROR_CANCELLED.to_hresult() { Outcome::Declined } else { Outcome::Failed(e.message().to_string()) };
        }
        WaitForSingleObject(info.hProcess, INFINITE);
        let mut code = 1;
        let _ = GetExitCodeProcess(info.hProcess, &mut code);
        let _ = CloseHandle(info.hProcess);
        if code == 0 { Outcome::Done } else { Outcome::Failed(crate::i18n::tr("Windows didn't take the certificate").into()) }
    }
}

fn registered() -> Vec<Package> {
    let all = PackageManager::new().and_then(|m| m.FindPackagesByUserSecurityIdNamePublisher(&HSTRING::new(), &NAME.into(), &PUBLISHER.into()));
    all.map(|v| v.into_iter().collect()).unwrap_or_default()
}

/// Takes it all back. The certificate stays if the administrator says No.
pub fn unregister() {
    for p in registered() {
        let gone = p.Id().and_then(|i| i.FullName()).and_then(|n| PackageManager::new()?.RemovePackageAsync(&n)?.join());
        if let Err(e) = gone {
            log::debug(&format!("identity: {e}"));
        }
    }
    if trusted() {
        as_admin(super::UNTRUST);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_package_is_the_one_in_the_manifest() {
        let m = include_str!("../../package/content/AppxManifest.xml");
        assert!(m.contains(&format!("Name=\"{NAME}\" Publisher=\"{PUBLISHER}\"")));
        // The installed exe's manifest must name the same one.
        let exe = belonging(include_bytes!("../../res/app.manifest"), true).unwrap();
        assert!(String::from_utf8(exe).unwrap().contains(&format!("publisher=\"{PUBLISHER}\" packageName=\"{NAME}\"")));
        assert!(PUBLISHER.ends_with(&unsafe { SUBJECT.to_string() }.unwrap()));
    }

    #[test]
    fn a_program_changes_sides_and_back() {
        let setup = include_bytes!("../../res/app.manifest");
        let app = belonging(setup, true).unwrap();
        assert_ne!(app, setup);
        assert_eq!(belonging(&app, true).unwrap(), app);
        assert_eq!(belonging(&app, false).unwrap(), setup);
        assert!(belonging(b"something else", true).is_err());
        assert!(belonging(&[&app[..], &app[..]].concat(), true).is_err());
    }

}
