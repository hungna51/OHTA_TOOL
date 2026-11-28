use std::ffi::c_void;
use std::ptr::{null, null_mut};

#[cfg(windows)]
#[repr(C)]
struct CryptoapiBlob {
    cb_data: u32,
    pb_data: *mut u8,
}

#[cfg(windows)]
#[link(name = "Crypt32")]
extern "system" {
    fn CryptProtectData(
        p_data_in: *const CryptoapiBlob,
        sz_data_descr: *const u16,
        p_optional_entropy: *const CryptoapiBlob,
        pv_reserved: *mut c_void,
        p_prompt_struct: *const c_void,
        dw_flags: u32,
        p_data_out: *mut CryptoapiBlob,
    ) -> i32;

    fn CryptUnprotectData(
        p_data_in: *const CryptoapiBlob,
        ppsz_data_descr: *mut *mut u16,
        p_optional_entropy: *const CryptoapiBlob,
        pv_reserved: *mut c_void,
        p_prompt_struct: *const c_void,
        dw_flags: u32,
        p_data_out: *mut CryptoapiBlob,
    ) -> i32;
}

#[cfg(windows)]
#[link(name = "Kernel32")]
extern "system" {
    fn LocalFree(hmem: *mut c_void) -> *mut c_void;
}

/// Mã hoá dữ liệu theo tài khoản Windows hiện tại (tương thích 1:1 với ProtectedData của .NET, hỗ trợ entropy tuỳ chọn).
#[cfg(windows)]
pub fn protect_current_user_with_entropy(plain: &[u8], entropy: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let mut input = CryptoapiBlob {
        cb_data: u32::try_from(plain.len()).map_err(|_| "Dữ liệu quá lớn cho DPAPI".to_string())?,
        pb_data: if plain.is_empty() { null_mut() } else { plain.as_ptr() as *mut u8 },
    };
    let mut entropy_blob = entropy.map(|e| CryptoapiBlob {
        cb_data: e.len() as u32,
        pb_data: if e.is_empty() { null_mut() } else { e.as_ptr() as *mut u8 },
    });
    let entropy_ptr = entropy_blob.as_mut().map_or(null(), |b| b as *const CryptoapiBlob);
    let mut output = CryptoapiBlob { cb_data: 0, pb_data: null_mut() };
    let ok = unsafe {
        CryptProtectData(&mut input, null(), entropy_ptr, null_mut(), null(), 0, &mut output)
    };
    if ok == 0 {
        return Err(format!("CryptProtectData thất bại (mã lỗi OS: {})", std::io::Error::last_os_error()));
    }
    let slice = unsafe { std::slice::from_raw_parts(output.pb_data, output.cb_data as usize) };
    let res = slice.to_vec();
    unsafe {
        if !output.pb_data.is_null() {
            LocalFree(output.pb_data as *mut c_void);
        }
    }
    Ok(res)
}

/// Mã hoá dữ liệu theo tài khoản Windows hiện tại (tương thích 1:1 với ProtectedData của .NET, không entropy).
#[cfg(windows)]
pub fn protect_current_user(plain: &[u8]) -> Result<Vec<u8>, String> {
    protect_current_user_with_entropy(plain, None)
}

/// Giải mã dữ liệu DPAPI do bản C# (.NET ProtectedData) hoặc Rust ghi theo tài khoản Windows hiện tại (hỗ trợ entropy tuỳ chọn).
#[cfg(windows)]
pub fn unprotect_current_user_with_entropy(cipher: &[u8], entropy: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let mut input = CryptoapiBlob {
        cb_data: u32::try_from(cipher.len()).map_err(|_| "Dữ liệu DPAPI quá lớn".to_string())?,
        pb_data: if cipher.is_empty() { null_mut() } else { cipher.as_ptr() as *mut u8 },
    };
    let mut entropy_blob = entropy.map(|e| CryptoapiBlob {
        cb_data: e.len() as u32,
        pb_data: if e.is_empty() { null_mut() } else { e.as_ptr() as *mut u8 },
    });
    let entropy_ptr = entropy_blob.as_mut().map_or(null(), |b| b as *const CryptoapiBlob);
    let mut output = CryptoapiBlob { cb_data: 0, pb_data: null_mut() };
    let ok = unsafe {
        CryptUnprotectData(&mut input, null_mut(), entropy_ptr, null_mut(), null(), 0, &mut output)
    };
    if ok == 0 {
        return Err(format!("CryptUnprotectData thất bại (mã lỗi OS: {})", std::io::Error::last_os_error()));
    }
    let slice = unsafe { std::slice::from_raw_parts(output.pb_data, output.cb_data as usize) };
    let res = slice.to_vec();
    unsafe {
        if !output.pb_data.is_null() {
            LocalFree(output.pb_data as *mut c_void);
        }
    }
    Ok(res)
}

/// Giải mã dữ liệu DPAPI do bản C# (.NET ProtectedData) hoặc Rust ghi theo tài khoản Windows hiện tại.
#[cfg(windows)]
pub fn unprotect_current_user(cipher: &[u8]) -> Result<Vec<u8>, String> {
    unprotect_current_user_with_entropy(cipher, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn dpapi_roundtrip_current_user() {
        let goc = b"refresh_token_thu_nghiem_utf8_ohta_teams";
        let ma_hoa = protect_current_user(goc).expect("CryptProtectData phai thanh cong");
        assert_ne!(ma_hoa.as_slice(), goc);
        let giai_ma = unprotect_current_user(&ma_hoa).expect("CryptUnprotectData phai thanh cong");
        assert_eq!(giai_ma, goc);

        let salt = b"OHTA-CSV-BANGGIA";
        let ma_hoa_muoi = protect_current_user_with_entropy(goc, Some(salt)).expect("DPAPI voi entropy");
        assert!(unprotect_current_user(&ma_hoa_muoi).is_err());
        let giai_ma_muoi = unprotect_current_user_with_entropy(&ma_hoa_muoi, Some(salt)).expect("Giai ma voi entropy");
        assert_eq!(giai_ma_muoi, goc);
    }
}
