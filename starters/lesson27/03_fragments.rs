macro_rules! record {
    ($name:expr { $($field:expr : $ty:expr),* $(,)? }) => {
        #[derive(Debug, Clone, PartialEq)]
        pub struct $name {
            $( pub $field: $ty ),*
        }

        impl $name {
            pub fn new($( $field: $ty ),*) -> Self {
                Self { $( $field ),* }
            }
        }
    };
}

record!(Hero { name: String, level: u32 });
record!(Item { title: &'static str, price: u32, magic: bool });

fn main() {
    let h = Hero::new("Ferris".into(), 12);
    println!("{h:?}");
}
