//! Compile each exercise as a separate module in a single test executable.
// Each module intentionally owns its usual list/tree fixtures, just like cargo sol.
#![allow(clippy::duplicate_mod)]

include!(concat!(env!("OUT_DIR"), "/exercises.rs"));
