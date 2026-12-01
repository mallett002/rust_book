use std::ops::Add;

fn main() {
    defining_traits_with_associated_types();
    using_default_generic_params_and_operator_overloading();
    // TODO: left off: https://doc.rust-lang.org/book/ch20-02-advanced-traits.html#disambiguating-between-identically-named-methods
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

    fn next(&mut self) -> Option<Self::Item> {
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
#[derive(Debug, Copy, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

// Example where RHS is default (Self, or more precisely, Point)
impl Add for Point {
    type Output = Point;

    fn add(self, rhs: Point) -> Point {
        Point {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

// Example customizing default type
#[derive(Debug)]
struct Millimeters(u32);
struct Meters(u32);

// Adding millimeters, but right hand side is in meters
impl Add<Meters> for Millimeters {
    type Output = Millimeters;

    fn add(self, other: Meters) -> Millimeters {
        Millimeters(self.0 + (other.0 * 1000))
    }
}

fn using_default_generic_params_and_operator_overloading() {
    // <PlaceHolderType=ConcreteType>
    // Example where we use the default Generic type for Add, which is Self:
    let result: Point = Point { x: 1, y: 0 } + Point { x: 2, y: 3 };

    println!("result: {:?}", result);

    assert_eq!(result, Point { x: 3, y: 3 },);

    // Example where we customize the default type:
    let dist_one = Millimeters(2000);
    let dist_two = Meters(100);

    let full_dist = dist_one + dist_two;

    println!("{:?}", full_dist);
}
