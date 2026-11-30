fn main() {
    defining_traits_with_associated_types();
    using_default_generic_params_and_operator_overloading();
}

// (defining_traits_with_associated_types) --------------------------------------------------------
// how iterator trait is defined
trait MyIterator {
    type Item; // associated type

    fn next(&mut self) -> Option<Self::Item>;
}

// associated traits vs generics
// associated trait:
struct Counter;

impl MyIterator for Counter {
    type Item = u32;

    fn next(&mut self) ->  Option<Self::Item> {
        None
    }
}

// generic:
trait MyGenericIterator<T> {
    fn next(&mut self) -> Option<T>;
}

fn defining_traits_with_associated_types() {
    // Associated type: connects type placeholder (like Item) with a trait.    
    // The trait can then use this type in their method signatures (like "fn next..")

    // When using generics: can change concrete type of T. Need to use type params to tell which
    // concrete type we want to use. 
    //
    // When using associated type (Item), the trait is associated with the provided type; no need
    // for type params.
}

// (using_default_generic_params_and_operator_overloading) ----------------------------------------
//

fn using_default_generic_params_and_operator_overloading() {

}
