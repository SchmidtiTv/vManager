//! End-to-end tests driving the built binary; every config lives in a temp dir, never the real one.

mod support;

mod archives;
mod basics;
mod config;
mod current;
mod folder;
mod hooks;
mod list;
mod pin_launch;
mod pins;
mod schedule;
mod shim_commands;
mod shims;
mod sweep;
