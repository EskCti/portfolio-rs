pub mod entity;
pub mod form;
pub mod page;
pub mod repository;
pub mod usecase;

#[cfg(not(target_arch = "wasm32"))]
pub mod handlers;
#[cfg(not(target_arch = "wasm32"))]
pub mod http_repository;
