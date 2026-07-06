#[macro_use]
extern crate rust_i18n;
i18n!("src/core/translation/locales");

pub mod api;
pub mod config;
pub mod constant;
pub mod core;
pub mod dto;
pub mod model;
pub mod repository;
pub mod service;
pub mod task;
pub mod use_case;
pub mod util;
