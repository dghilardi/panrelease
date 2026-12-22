#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn stdout(message: &str) {
    print!("{message}");
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn stdout(message: &str) {
    node::write_sync(1, message);
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn stderr(message: &str) {
    eprint!("{message}");
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn stderr(message: &str) {
    node::write_sync(2, message);
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn read_line() -> anyhow::Result<String> {
    use std::io::{self, Write};

    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    Ok(line)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn read_line() -> anyhow::Result<String> {
    let buffer = js_sys::Uint8Array::new_with_length(1);
    let mut line = Vec::new();
    // Read only through the newline so a pipe can supply answers for later prompts.
    while node::read_sync(0, &buffer, 0, 1)
        .map_err(|error| anyhow::anyhow!("Could not read stdin: {error:?}"))?
        != 0
    {
        let byte = buffer.get_index(0);
        if byte == b'\n' {
            break;
        }
        line.push(byte);
    }
    Ok(String::from_utf8(line)?)
}

#[cfg(target_arch = "wasm32")]
mod node {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "fs")]
    extern "C" {
        #[wasm_bindgen(js_name = writeSync)]
        pub(super) fn write_sync(fd: u32, message: &str);

        #[wasm_bindgen(js_name = readSync, catch)]
        pub(super) fn read_sync(
            fd: u32,
            buffer: &js_sys::Uint8Array,
            offset: u32,
            length: u32,
        ) -> Result<u32, JsValue>;
    }
}
