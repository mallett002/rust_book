// pull in a.rs & b/mod.rs contents:
mod a;
mod b;

// pull in utils/core/mod.rs contents:
mod utils {
    pub mod core;
}

fn main() {
    a::function();
    b::function();
    utils::core::function();
}
