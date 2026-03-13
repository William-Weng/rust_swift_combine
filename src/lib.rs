use std::ffi::{CString, CStr};
use std::os::raw::c_char;

/// Caesar Cipher加密函式庫
/// # 參數
/// - `input` - 要加密的C字串
/// - `shift` - 位移量，表示每個字母應該向右移動多少位
/// # 回傳
/// - 返回一個指向加密後C字串的指標，使用者需要在使用完加密後的字串後，調用`caesar_free`函式來釋放記憶體
#[unsafe(no_mangle)]
pub extern "C" fn caesar_encrypt(input: *const c_char, shift: u8) -> *mut c_char {
    unsafe {
        let c_str = CStr::from_ptr(input);
        let rust_str = c_str.to_str().unwrap();
        let encrypted = _caesar_encrypt(rust_str.to_string(), shift).unwrap();
        CString::new(encrypted).unwrap().into_raw()
    }
}

/// 釋放由caesar_encrypt分配的記憶體
/// # 參數
/// - `ptr` - 由caesar_encrypt返回的指向加密字串的指標
#[unsafe(no_mangle)]
pub extern "C" fn caesar_free(ptr: *mut c_char) {
    unsafe { let _ = CString::from_raw(ptr); }
}

/// Caesar Cipher加密函式
/// # 參數
/// - `text` - 要加密的文字訊息
/// - `shift` - 位移量，表示每個字母應該向右移動多少位
/// # 回傳
/// - `Ok(String)` - 加密後的文字訊息
/// - `Err(String)` - 發生錯誤時的錯誤訊息
fn _caesar_encrypt(text: String, shift: u8) -> Result<String, String> {

    Ok(text.chars()
        .map(|c| if c.is_ascii_uppercase() {
            ((c as u8 - b'A' + shift) % 26 + b'A') as char
        } else if c.is_ascii_lowercase() {
            ((c as u8 - b'a' + shift) % 26 + b'a') as char
        } else { c }
        )
        .collect()
    )
}