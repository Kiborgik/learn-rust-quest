# Bestiary

Every compiler error is a beast. The game shows its card when you meet it.

| Code | Name | What it means | What to do |
|---|---|---|---|
| E0004 | The Forgotten Case | A `match` forgets a case. | Add an arm for it, or `_ => ...` for the rest. |
| E0005 | The Loose Let | This `let` pattern doesn't always fit. | Use `if let` or `let ... else`. |
| E0015 | The Time Traveler | A constant is made while building, but this function only runs later. | Make it a `const fn`, or use `LazyLock`. |
| E0023 | The Miscounted Fields | A pattern has the wrong number of fields. | Count again, or write `..` for the rest. |
| E0026 | The Phantom Field | A pattern asks for a field that doesn't exist. | Check the names in the struct. |
| E0027 | The Forgotten Field | A pattern leaves out some fields. | Name them all, or add `..` at the end. |
| E0040 | The Early Grave | You can't call the `drop` method yourself. | Write `drop(value)` instead of `value.drop()`. |
| E0046 | The Half-Finished Contract | An `impl` is missing something that the trait needs. | Write the missing function or type. |
| E0050 | The Miscounted Contract | A method takes more or fewer values than its trait says. | Copy the line from the trait. |
| E0053 | The Wrong Contract | A method has other types than its trait says. | Copy the line from the trait. |
| E0061 | The Miscounted Call | A function gets too many or too few values. | Look at its definition and count. |
| E0063 | The Unfinished Golem | A struct is built without all of its fields. | Fill in the missing ones. |
| E0069 | The Empty Hand | The function has to return a value, but `return;` returns nothing. | Return a value. |
| E0072 | The Endless Doll | A type contains itself, so it would be endlessly big. | Put a `Box` in between. |
| E0106 | The Missing Lifetime | Rust doesn't know how long this reference lives. | Add a lifetime like `'a`, or own the value. |
| E0107 | The Wrong Brackets | A type or function gets the wrong number of things in `< >`. | Check how many it needs. |
| E0117 | The Border Guard | Neither the trait nor the type is yours. | Put the type into a struct of your own. |
| E0119 | The Twin Contracts | Two `impl`s of the same trait fit one type. | Delete one, or make them fit fewer types. |
| E0133 | The Warning Sign | This is `unsafe`, and you have to say so. | Check the rules, then wrap it in `unsafe { }`. |
| E0220 | The Unknown Type | The trait has no type with this name. | Look at the `type` lines in the trait. |
| E0252 | The Name Twins | Two imports have the same name. | Rename one with `as`. |
| E0261 | The Unknown Lifetime | You use a lifetime that isn't declared. | Write it after the name, like `fn f<'a>(...)`. |
| E0267 | The Caged Break | A `break` or `continue` is in a closure, and not in a loop. | Use `return`, or move it out. |
| E0268 | The Break Without a Loop | A `break` or `continue` is not in a loop. | Check your braces. |
| E0271 | The Wrong Inner Type | The trait is right, but a type inside of it is different. | Read what `Item`, `Output` or `Error` should be. |
| E0277 | The Missing Trait | A type doesn't have a trait that you need here. | Derive it, implement it, or convert the value first. |
| E0282 | The Undecided One | Rust can't find out a type here. | Write it down, like `let x: Vec<u32>`. |
| E0283 | The Many-Faced One | More than one type is possible, and Rust doesn't guess. | Write which one you want, like `.sum::<u32>()`. |
| E0284 | The Many Answers | More than one type is possible for the result. | Write which one you want. |
| E0308 | The Shapeshifter | Rust expects one type and finds another. | Read both names. Convert one, or use another value. |
| E0310 | The Short-Lived Guest | This type may have a reference that ends too early. | Add `+ 'static`, or a lifetime. |
| E0368 | The Stubborn Sum | `+=` or a similar operator doesn't work with this type. | Is it a reference? Try `*x += 1`. Your own type needs `AddAssign`. |
| E0369 | The Odd Couple | You can't add or compare these two values. | Derive `PartialEq`, implement the operator, or convert one side. |
| E0373 | The Runaway Closure | A closure can live longer than the values that it borrows. | Write `move` before the closure. |
| E0381 | The Empty Chest | You use a variable before it has a value. | Give it a value in every case. |
| E0382 | The Moved One | You use a value that you already gave away. | Lend it with `&`, or `.clone()` it. |
| E0384 | The Stone Variable | You change a variable, but it isn't `mut`. | Write `let mut`. |
| E0392 | The Unused Letter | A type has a `T` or `'a`, but never uses it. | Use it in a field, or in a `PhantomData`. |
| E0403 | The Double Letter | Two generics have the same name. | Rename one. |
| E0404 | The False Contract | You use something as a trait that isn't one. | Check the name after `impl` or `:`. |
| E0405 | The Unknown Contract | Rust doesn't know this trait here. | Import it with `use`, or check the spelling. |
| E0407 | The Extra Method | This method isn't part of the trait. | Move it into a plain `impl` block. |
| E0415 | The Echo | Two parameters have the same name. | Rename one. |
| E0416 | The Double Name | A pattern uses the same name twice. | Rename one, or compare the two afterwards. |
| E0422 | The Unknown Golem | You build a struct that Rust can't find. | Check the name and your `use` lines. |
| E0423 | The Wrong Costume | You use a name as something it is not. | A macro needs a `!`, a struct needs `{ }`. |
| E0424 | The Lost Self | There is no `self` in this function. | Add `&self` as the first parameter. |
| E0425 | The Nameless One | Rust doesn't know this name. | Check the spelling. Create it first, or import it. |
| E0428 | The Double Booking | Two things in one place have the same name. | Rename or delete one. |
| E0432 | The Broken Signpost | Rust can't find what this `use` line asks for. | Check the path, your `mod` lines and `Cargo.toml`. |
| E0433 | The Wrong Turn | Rust can't find one part of this path. | Add a `use`, or the crate to `Cargo.toml`. |
| E0434 | The Walled-In Function | An inner `fn` can't see the variables around it. | Use a closure, or give it the value as an argument. |
| E0435 | The Unsure Size | The size of an array must be known when you compile. | Use a `const`, or a `Vec`. |
| E0449 | The Useless pub | `pub` has no meaning here. | Delete it. |
| E0451 | The Locked Field | You fill a private field from outside. | Use a function like `new`, or make the field `pub`. |
| E0499 | The Two Writers | Two borrows want to change the same thing at the same time. | First finish with one of them, then start the other. For two places in one list, there is `get_disjoint_mut`. |
| E0502 | The Reader and the Writer | You want to change a value, but another borrow still reads it. | Finish reading first, or copy what you need. |
| E0503 | The Busy Desk | You use a value while a `&mut` borrow of it is still in use. | Use the value after the borrow has ended. |
| E0505 | The Stolen Loan | You give away a value that is still borrowed. | First finish with the borrow, or clone the value. |
| E0506 | The Changed Loan | You change a value that is still borrowed. | Do it after the last use of the borrow. |
| E0507 | The Pickpocket | You move a value out of something that is only borrowed. | Try `&`, `.clone()` or `.take()`. |
| E0508 | The Hole in the List | You take one item out of an array or a slice. That would leave a hole. | Use `swap`, borrow it with `&`, or clone it. |
| E0515 | The Vanishing Gift | You return a reference to a value that ends with the function. | Return the value itself. |
| E0521 | The Escape Artist | A reference leaves the function, but it doesn't live long enough. | Own the data, or ask for `'static`. |
| E0525 | The One-Shot | This closure gives something away, so it can only run once. | Clone the value inside of it, or accept an `FnOnce`. |
| E0533 | The Bare Variant | This variant has named fields, and you use it without them. | Write them in `{ }`, like `Hit { hp: 3 }`. |
| E0559 | The Wrong Label | This variant has no field with that name. | Check the `enum`. |
| E0560 | The Extra Field | This struct has no field with that name. | Check the `struct`. |
| E0571 | The Generous Break | Only `loop` can return a value with `break`. | Store it in a variable, or use `loop`. |
| E0576 | The Unknown Item | The trait has nothing with this name. | Check the spelling after the `::`. |
| E0583 | The Empty Shelf | `mod x;` is there, but its file isn't. | Create `x.rs` in the right folder. |
| E0593 | The Miscounted Closure | A closure takes the wrong number of values. | Check how many values it gets. A pair needs brackets: `\|(a, b)\|`. |
| E0594 | The Sealed Room | You change something that you can only read. | Make it `mut`, or borrow it with `&mut`. |
| E0596 | The Read-Only Key | You want a `&mut` of something that isn't `mut`. | Write `let mut`, or ask for `&mut` in the function. |
| E0597 | The Dying Candle | A borrow lives longer than its value. | Create the value earlier, so that it lives longer. |
| E0599 | The Missing Skill | This type has no such method. | Check the spelling, import the trait, or write it. |
| E0600 | The Upside-Down Sign | `!` or `-` doesn't work on this type. | Compare it, like `x == 0`, or use a method. |
| E0601 | The Headless Program | There is no `fn main()`. | Write one. |
| E0603 | The Locked Door | This is private to its module. | Write `pub` before it. |
| E0604 | The Shy Letter | Only a `u8` becomes a `char` with `as`. | Use `char::from_u32` or `char::from_digit`. |
| E0605 | The Impossible Cast | `as` only works between simple types. | Use `into()`, `from()` or `parse()`. |
| E0608 | The Drawer That Won't Open | You can't use `[ ]` with this type. | Use `.get()`, `.chars().nth()` or another collection. |
| E0609 | The Missing Field | There is no field with that name. | Check the `struct`. |
| E0610 | The Hollow Number | A simple value has no fields. | Did you mean another variable? |
| E0614 | The False Pointer | You write a `*` before something that isn't a reference. | Delete it. |
| E0615 | The Forgotten Call | This is a method, not a field. | Add `()`. |
| E0616 | The Secret Field | This field is private. | Use a method, or make it `pub`. |
| E0618 | The Silent Function | You call something that isn't a function. | Delete the `()`, or check the name. |
| E0621 | The Uneven Lifetimes | One reference has a lifetime, and the other one doesn't. | Give both the same one. |
| E0624 | The Secret Method | This method is private. | Write `pub` before it, or use another one. |
| E0689 | The Unsure Number | Rust doesn't know which kind of number this is. | Write it: `2.0_f64`. |
| E0716 | The Soap Bubble | A value ends at the end of its line, but you still borrow it. | Give it a name with `let`. |
| E0728 | The Impatient One | `.await` only works in `async` code. | Write `async` before the `fn`. |
| E0746 | The Unknown Size | The size of this return type isn't known. | Return `impl Trait` or `Box<dyn Trait>`. |
| E0765 | The Endless Text | A text never ends. | Add the missing `"`. |
| E0782 | The Bare Trait | A trait is used like a type. | Write `dyn Trait` or `impl Trait`. |
