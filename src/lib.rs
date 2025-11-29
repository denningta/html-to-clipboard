use arboard::Clipboard;
use std::ffi::CStr;
use std::os::raw::c_char;

/// Copies the given HTML string to the system clipboard.
///
/// # Safety
///
/// The `html_content` pointer must be a valid, null-terminated C string.
#[no_mangle]
pub extern "C" fn copy_html_to_clipboard(html_content: *const c_char) {
    if html_content.is_null() {
        return;
    }

    let c_str = unsafe { CStr::from_ptr(html_content) };
    let html_slice = match c_str.to_str() {
        Ok(s) => s,
        Err(_) => return, // Or handle the error in a way that makes sense for your library
    };

    let mut clipboard = match Clipboard::new() {
        Ok(cb) => cb,
        Err(_) => return, // Or handle the error
    };

    let _ = clipboard.set_html(html_slice, None);
}
