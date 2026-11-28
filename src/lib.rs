#[cfg(any(target_arch = "wasm32", test))]
mod geometry;
#[cfg(any(target_arch = "wasm32", test))]
mod parameter_names;
#[cfg(any(target_arch = "wasm32", test))]
mod perforation;

#[cfg(target_arch = "wasm32")]
mod plugin;
