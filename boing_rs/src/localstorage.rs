use sapp_jsutils::JsObject;

// Version number - must match `version` in localstorage.js
pub const LOCALSTORAGE_CRATE_VERSION: u32 = 1;

// Declare foreign functions from JavaScript
//
// These functions are implemented in localstorage.js
// and registered via the plugin system
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    /// Calls the JavaScript perform_demo() function
    fn set_to_localstorage(key: JsObject, value: JsObject);
    fn get_from_localstorage(key: JsObject) -> JsObject;

}

// Version function that JS calls to check compatibility
//
// JavaScript looks for `{plugin_name}_crate_version` -> `localstorage_crate_version`
#[unsafe(no_mangle)]
pub extern "C" fn localstorage_crate_version() -> u32 {
    LOCALSTORAGE_CRATE_VERSION
}

// calls unsafe localstorage set
pub fn set(key: &str, value: &str) {
    unsafe {
        set_to_localstorage(JsObject::string(key), JsObject::string(value));
    }
}

// calls unsafe localstorage get
pub fn get(key: &str) -> Option<String> {
    let mut out = String::new();
    unsafe {
        let obj = get_from_localstorage(JsObject::string(key));
        // Check if the object is nil (null or undefined from JS)
        // localStorage.getItem returns null when key doesn't exist

        if obj.is_undefined() {
            return None;
        }
        obj.to_string(&mut out);
    }
    if out.is_empty() {
        return None;
    }
    Some(out)
}
