// use crate/utils/core/mod.rs contents here in crate/b/mod.rs

use crate::utils::core;

pub fn function() {
    println!("Hello b!");
    core::function();
    // crate::utils::core::function(); // could just do this. "use crate..." just makes it nicer
}
