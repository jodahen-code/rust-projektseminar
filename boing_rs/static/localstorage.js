// Will be called when wasm_exports and wasm_memory will be available
function on_init() {}

register_plugin = function (importObject) {
    // make perform_demo() function available to call from rust
    importObject.env.set_to_localstorage = set_to_localstorage;
    importObject.env.get_from_localstorage = get_from_localstorage;
};

// register this plugin in miniquad, required to make plugin's functions available from rust
miniquad_add_plugin({
    register_plugin,
    on_init,
    name: "localstorage",
    version: 1,
});

function set_to_localstorage(key, value) {
    localStorage.setItem(consume_js_object(key), consume_js_object(value));
}

function get_from_localstorage(key) {
    let val = localStorage.getItem(consume_js_object(key));
    // Return undefined (not null) when key doesn't exist
    // This ensures JsObject::is_nil() works correctly in Rust
    if (val === null) {
        return js_object(undefined);
    }

    return js_object(val);
}
