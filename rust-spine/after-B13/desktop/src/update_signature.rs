use std::{fs::File, path::Path};

#[cfg(not(windows))]
pub(super) fn verify(_: &Path, _: &File, _: &[String]) -> Result<(), String> {
    Err("Update signature verification requires Windows".into())
}

#[cfg(windows)]
pub(super) fn verify(path: &Path, download: &File, allowed: &[String]) -> Result<(), String> {
    use std::{
        os::windows::{ffi::OsStrExt, io::AsRawHandle},
        ptr,
    };
    use windows_sys::Win32::Security::{Cryptography::*, WinTrust::*};

    fn name(
        certificate: *const CERT_CONTEXT,
        kind: u32,
        arg: *const std::ffi::c_void,
    ) -> Option<String> {
        // WinTrust owns the certificate until the state is closed.
        let size = unsafe { CertGetNameStringW(certificate, kind, 0, arg, ptr::null_mut(), 0) };
        if !(2..=65_536).contains(&size) {
            return None;
        }
        let mut characters = vec![0; size as usize];
        let written =
            unsafe { CertGetNameStringW(certificate, kind, 0, arg, characters.as_mut_ptr(), size) };
        if written != size {
            return None;
        }
        String::from_utf16(&characters[..characters.len() - 1]).ok()
    }

    let path = path
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect::<Vec<_>>();
    let mut file = WINTRUST_FILE_INFO {
        cbStruct: std::mem::size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: path.as_ptr(),
        hFile: download.as_raw_handle(),
        ..Default::default()
    };
    let mut trust = WINTRUST_DATA {
        cbStruct: std::mem::size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_WHOLECHAIN,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut file },
        dwStateAction: WTD_STATEACTION_VERIFY,
        ..Default::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // The path, file info and trust data remain live until the final CLOSE call.
    let accepted = unsafe {
        if WinVerifyTrust(
            ptr::null_mut(),
            &mut action,
            (&mut trust as *mut WINTRUST_DATA).cast(),
        ) != 0
            || trust.hWVTStateData.is_null()
        {
            false
        } else {
            let provider = WTHelperProvDataFromStateData(trust.hWVTStateData);
            let signer = if provider.is_null() {
                None
            } else {
                WTHelperGetProvSignerFromChain(provider, 0, 0, 0).as_ref()
            };
            let certificate = signer
                .filter(|row| row.csCertChain > 0)
                .and_then(|row| row.pasCertChain.as_ref())
                .map(|row| row.pCert)
                .filter(|cert| !cert.is_null());
            certificate.is_some_and(|certificate| {
                let common = name(certificate, CERT_NAME_ATTR_TYPE, c"2.5.4.3".as_ptr().cast());
                let format = CERT_X500_NAME_STR | CERT_NAME_STR_REVERSE_FLAG;
                let subject = name(
                    certificate,
                    CERT_NAME_RDN_TYPE,
                    (&format as *const u32).cast(),
                );
                allowed.iter().any(|publisher| {
                    common.as_ref() == Some(publisher) || subject.as_ref() == Some(publisher)
                })
            })
        }
    };
    trust.dwStateAction = WTD_STATEACTION_CLOSE;
    // The same action and data release the verification state on every exit.
    unsafe {
        WinVerifyTrust(
            ptr::null_mut(),
            &mut action,
            (&mut trust as *mut WINTRUST_DATA).cast(),
        )
    };
    if accepted {
        Ok(())
    } else {
        Err("ERR_UPDATER_INVALID_SIGNATURE".into())
    }
}
