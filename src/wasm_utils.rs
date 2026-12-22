use wasm_bindgen::prelude::*;

pub fn set_panic_hook() {
    // When the `console_error_panic_hook` feature is enabled, we can call the
    // `set_panic_hook` function at least once during initialization, and then
    // we will get better error messages if our code ever panics.
    //
    // For more details see
    // https://github.com/rustwasm/console_error_panic_hook#readme
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
extern "C" {
    // Use `js_namespace` here to bind `console.log(..)` instead of just
    // `log(..)`
    #[wasm_bindgen(js_namespace = console)]
    pub fn log(s: &str);

    // The `console.log` is quite polymorphic, so we can bind it with multiple
    // signatures. Note that we need to use `js_name` to ensure we always call
    // `log` in JS.
    #[wasm_bindgen(js_namespace = console, js_name = log)]
    fn log_u32(a: u32);

    // Multiple arguments too!
    #[wasm_bindgen(js_namespace = console, js_name = log)]
    fn log_many(a: &str, b: &str);
}

#[wasm_bindgen(module = "fs")]
extern "C" {
    #[wasm_bindgen(js_name = readFileSync, catch)]
    pub fn read_file(path: &str) -> Result<Vec<u8>, JsValue>;

    #[wasm_bindgen(js_name = writeFileSync, catch)]
    pub fn write_file(path: &str, content: &str) -> Result<(), JsValue>;
}

#[wasm_bindgen(module = "/src/system/runtime.js")]
extern "C" {
    #[wasm_bindgen(js_name = resolvePath, catch)]
    pub fn resolve_path(path: &str) -> Result<String, JsValue>;

    #[wasm_bindgen(js_name = isFile, catch)]
    pub fn is_file(path: &str) -> Result<bool, JsValue>;

    #[wasm_bindgen(js_name = isDirectory, catch)]
    pub fn is_directory(path: &str) -> Result<bool, JsValue>;

    #[wasm_bindgen(js_name = validateCommand, catch)]
    pub fn validate_command(program: &str, cwd: &str) -> Result<(), JsValue>;

    #[wasm_bindgen(js_name = runCommand, catch)]
    pub fn run_command(program: &str, args: js_sys::Array, cwd: &str) -> Result<(), JsValue>;

    #[wasm_bindgen(js_name = commandOutput, catch)]
    pub fn command_output(program: &str, args: js_sys::Array, cwd: &str) -> Result<Vec<u8>, JsValue>;
}

pub mod process {

    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = process)]
    extern "C" {

        #[wasm_bindgen(js_name = env, thread_local_v2)]
        pub static ENV: JsValue;
    }
}
