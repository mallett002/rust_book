use std::ops::Add;

fn main() {
    defining_traits_with_associated_types();
    using_default_generic_params_and_operator_overloading();
    disambiguating_between_identically_named_methods();
    // TODO: left off: https://doc.rust-lang.org/book/ch20-02-advanced-traits.html#using-supertraits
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

// disambiguating_between_identically_named_methods -----------------------------------------------
trait Pilot {
    fn fly(&self);
}

trait Wizard {
    fn fly(&self);
}

struct Human;

impl Pilot for Human {
    fn fly(&self) {
        println!("This is your captain speaking.");
    }
}

impl Wizard for Human {
    fn fly(&self) {
        println!("Up, Up, and Away!");
    }
}

impl Human {
    fn fly(&self) {
        println!("*waving arms furiously*");
    }
}

// Non-method functions --------------------
trait Animal {
    fn baby_name() -> String; 
}

struct Dog;

impl Dog {
    fn baby_name() -> String {
        String::from("Spot")
    }
}

impl Animal for Dog {
    fn baby_name() -> String {
        String::from("puppy")
    }
}

fn disambiguating_between_identically_named_methods() {
    println!("\ndisambiguating_between_identically_named_methods:");

    // Human implements Pilot and Wizard (which have a fly method)
    // Human also has its own fly method
    // Defaults to Human.fly:
    let human = Human {};
    human.fly();

    // use the Pilot trait's fly:
    Pilot::fly(&human);

    // use the Wizard trait's fly:
    Wizard::fly(&human);

    // Disambiguating between associated functions that aren't methods:
    println!("A baby dog is called a {}", Dog::baby_name()); // -> Spot

    // Have to use the fully qualified syntax to get the Animal -> Dog:: baby_name
    println!("A baby anmial dog is called a {}", <Dog as Animal>::baby_name()); // -> puppy
}
