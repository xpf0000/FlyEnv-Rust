//! Read-only family names. No font files or registration are needed.
use core_foundation::{
    array::{CFArray, CFArrayRef},
    base::TCFType,
    string::CFString,
};

#[link(name = "CoreText", kind = "framework")]
unsafe extern "C" {
    fn CTFontManagerCopyAvailableFontFamilyNames() -> CFArrayRef;
}

pub fn families() -> Result<Vec<String>, &'static str> {
    // SAFETY: This Core Text query has no arguments and returns a retained array.
    let names = unsafe { CTFontManagerCopyAvailableFontFamilyNames() };
    if names.is_null() {
        return Err("Unable to read installed font families");
    }
    // SAFETY: Core Text guarantees an array of CFString. Transfer its one Copy
    // reference to the wrapper, which outlives all borrowed elements below.
    let names = unsafe { CFArray::<CFString>::wrap_under_create_rule(names) };
    let mut items: Vec<_> = names.iter().map(|name| name.to_string()).collect();
    items.sort_unstable_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    items.dedup();
    Ok(items)
}
