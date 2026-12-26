# Facts

True stories for the chests, each with its source. Read the source before you add one.

| Fact | Source |
|---|---|
| Rust began in 2006 because an elevator was broken. Its software had crashed, and Graydon Hoare lived in that building. | https://en.wikipedia.org/wiki/Rust_(programming_language) |
| Rust has its name from fungi, not from old iron. Rust fungi are "over-engineered for survival". | https://en.wikipedia.org/wiki/Rust_(programming_language) |
| The first Rust compiler was written in OCaml, in about 38,000 lines. In 2011 one written in Rust took over. | https://en.wikipedia.org/wiki/Rust_(programming_language) |
| Early Rust had a garbage collector. When ownership worked well, nearly nobody used it any more, and it was removed. | https://en.wikipedia.org/wiki/Rust_(programming_language) |
| Rust 1.0 came out on May 15, 2015. | https://blog.rust-lang.org/2015/05/15/Rust-1.0/ |
| Ferris the crab was drawn by Karen Rustad Tölva. He is the unofficial mascot of Rust, and everybody may use him. | https://rustacean.net/ |
| Linux 6.1 is the first kernel with support for Rust. | https://en.wikipedia.org/wiki/Rust_for_Linux |
| In 2019, 76% of the security holes in Android were memory bugs. In 2024 it was 24%, because new code is written in languages like Rust. | https://security.googleblog.com/2024/09/eliminating-memory-safety-vulnerabilities-Android.html |
| About 70% of the security holes that Microsoft fixes each year are memory bugs. | https://www.microsoft.com/en-us/msrc/blog/2019/07/a-proactive-approach-to-more-secure-code |
| Discord had a service that got slow every 2 minutes, when Go collected its garbage. The new version in Rust has no such spikes. | https://discord.com/blog/why-discord-is-switching-from-go-to-rust |
| Pingora, written in Rust, serves over 1 trillion requests a day for Cloudflare. It needs a third of the CPU and memory of the old program. | https://blog.cloudflare.com/how-we-built-pingora-the-proxy-that-connects-cloudflare-to-the-internet/ |
| Firefox has a CSS engine in Rust that uses every core of your PC. It can run up to 18 times faster than on one core. | https://hacks.mozilla.org/2017/08/inside-a-super-fast-css-engine-quantum-css-aka-stylo/ |
| A new Rust comes out every six weeks. Before that, it waits six weeks as a beta, so that people can test it. | https://doc.rust-lang.org/book/appendix-07-nightly-rust.html |
| Crates of different editions work together. A crate of edition 2024 can use one of edition 2015. | https://doc.rust-lang.org/edition-guide/editions/index.html |
| Before a release, a tool called Crater builds a large number of crates and runs their tests with the old and the new compiler. So the Rust team sees what would break. | https://github.com/rust-lang/crater |
| `::<>` is called the turbofish. The compiler has a test for it, the "Bastion of the Turbofish", with a poem inside. | https://github.com/rust-lang/rust/blob/master/tests/ui/parser/bastion-of-the-turbofish.rs |
| An `Option<Box<T>>` needs no more memory than a `Box<T>`. Rust uses the address 0 for `None`. | https://doc.rust-lang.org/std/option/index.html |
| An empty `Vec` costs no memory on the heap. It asks for some when you push the first element. | https://doc.rust-lang.org/std/vec/struct.Vec.html |
| A `char` always has four bytes. In a `String` the same letter often needs only one. | https://doc.rust-lang.org/std/primitive.char.html |
| The function `drop` has an empty body. It takes the value, and at its end the value is freed. The docs say: "This function is not magic." | https://doc.rust-lang.org/std/mem/fn.drop.html |
| The `sort` of a slice is called driftsort. Orson Peters and Lukas Bergdoll made it. It is very fast when the list is already sorted or reversed. | https://doc.rust-lang.org/std/primitive.slice.html |
| The `HashMap` of Rust is a copy of a design from Google, called SwissTable. The first one was written in C++. | https://doc.rust-lang.org/std/collections/struct.HashMap.html |
| In 1947 a computer at Harvard stopped working. The people found a moth in a relay and taped it into the log book. | https://en.wikipedia.org/wiki/Software_bug |
| Edison already wrote about "bugs" in his inventions in 1878. The word is older than the computer. | https://en.wikipedia.org/wiki/Bug_(engineering) |
| In 1996 the first Ariane 5 rocket left its path after 37 seconds and blew up. A 64-bit float did not fit into a 16-bit integer. | https://en.wikipedia.org/wiki/Ariane_flight_V88 |
| In 1999 NASA lost a probe at Mars. One program counted in pound-force seconds, the other one expected newton-seconds. A newtype for each unit would have caught it. | https://en.wikipedia.org/wiki/Mars_Climate_Orbiter |
| The Therac-25 was a machine against cancer. A race condition in its code gave some patients far too much radiation, and people died. Safe code matters. | https://en.wikipedia.org/wiki/Therac-25 |
| Tony Hoare invented the null reference in 1965. Later he called it his "billion-dollar mistake". Rust has `Option` instead. | https://en.wikipedia.org/wiki/Null_pointer |
| Ada Lovelace described how a machine could calculate Bernoulli numbers. Many call it the first computer program. The machine was never finished. | https://en.wikipedia.org/wiki/Ada_Lovelace |
| The Morris worm of 1988 was one of the first on the Internet. One of its ways in was a buffer overflow in a small network service. | https://en.wikipedia.org/wiki/Morris_worm |
| Heartbleed let strangers read the memory of web servers. The reason was one missing bounds check. In Rust, `v[i]` always checks. | https://en.wikipedia.org/wiki/Heartbleed |
| On 19 January 2038, clocks that count seconds in 32 bits will overflow and jump back to 1901. | https://en.wikipedia.org/wiki/Year_2038_problem |
| Unix time counts the seconds since 1 January 1970. | https://en.wikipedia.org/wiki/Unix_time |
| Level 256 of Pac-Man can't be finished. An integer overflow makes the game load it wrong. | https://en.wikipedia.org/wiki/Pac-Man |
| In Donkey Kong, the time for level 22 overflows. Mario has only a few seconds, and the game ends there. | https://en.wikipedia.org/wiki/Integer_overflow |
| The video of Gangnam Style had more views than fit into an `i32`. YouTube had to change its counter to 64 bits. | https://en.wikipedia.org/wiki/Gangnam_Style |
| The Boeing 787 had to be switched off and on from time to time. An integer overflow could turn off its power in the air. | https://en.wikipedia.org/wiki/Integer_overflow |
| A Patriot battery had been running for 100 hours, and its clock was wrong by a third of a second. That meant 600 meters, and it missed. | https://en.wikipedia.org/wiki/MIM-104_Patriot |
| In 1994 a bug in the Pentium made some divisions wrong. It cost Intel 475 million dollars. | https://en.wikipedia.org/wiki/Pentium_FDIV_bug |
| When Apollo 11 landed on the moon, its computer ran out of memory and showed the errors 1201 and 1202. It was built to go on with the important work, so they landed. | https://en.wikipedia.org/wiki/Apollo_Guidance_Computer |
| In 2012 a trading program at Knight Capital went wild for about 45 minutes. The company lost 460 million dollars. | https://en.wikipedia.org/wiki/Knight_Capital_Group |
| On the last day of 2008, many Zune music players froze. Their clock could not handle a leap year. | https://en.wikipedia.org/wiki/Zune |
| Gandhi with nuclear weapons in Civilization, because of an integer underflow? A nice story, but it is an urban legend. | https://en.wikipedia.org/wiki/Nuclear_Gandhi |
| UTF-8 was designed on a placemat in a diner in New Jersey, on September 2, 1992, by Ken Thompson and Rob Pike. | https://en.wikipedia.org/wiki/UTF-8 |
| The word "algorithm" comes from a name: al-Khwarizmi, a mathematician of the 9th century. | https://en.wikipedia.org/wiki/Algorithm |
| "Byte" comes from "bite". It is spelled with a y, so that nobody turns it into "bit" by accident. | https://en.wikipedia.org/wiki/Byte |
| Tony Hoare invented quicksort in 1959 as a student in Moscow. He had to sort Russian words to look them up in a dictionary. | https://en.wikipedia.org/wiki/Quicksort |
| Explain your code to a rubber duck, and you often find the bug yourself. The idea comes from the book The Pragmatic Programmer. | https://en.wikipedia.org/wiki/Rubber_duck_debugging |
| Grace Hopper wrote one of the first compilers, the A-0. It worked more like a linker of today. | https://en.wikipedia.org/wiki/Grace_Hopper |
| Margaret Hamilton led the team that wrote the flight software of Apollo. She came up with the words "software engineering". | https://en.wikipedia.org/wiki/Margaret_Hamilton_(software_engineer) |
| "git" is British slang for a silly person. Linus Torvalds says that he names all his projects after himself. | https://en.wikipedia.org/wiki/Git |
| `bool` has its name from George Boole. He turned logic into algebra in 1847. | https://en.wikipedia.org/wiki/Boolean_algebra |
| "hello, world" comes from a paper that Brian Kernighan wrote in 1974 to teach C. | https://en.wikipedia.org/wiki/%22Hello,_World!%22_program |
| Big-endian and little-endian come from Gulliver's Travels. There, two peoples fight about the right end to open an egg. | https://en.wikipedia.org/wiki/Endianness |
| In 2024 a memory chip in the space probe Voyager 1 broke. The engineers on Earth moved its code to another place in memory, and it works again. | https://en.wikipedia.org/wiki/Voyager_1 |
| Nature invented the crab at least five times. Different animals turned into crabs, each on its own. This is called carcinisation. | https://en.wikipedia.org/wiki/Carcinisation |
| Hermit crabs line up by size around a big empty shell. When one moves in, everybody else moves one shell up. That is a chain of moves, without a copy. | https://en.wikipedia.org/wiki/Hermit_crab |
| The coconut crab is the biggest land arthropod. It weighs up to 4.1 kg. | https://en.wikipedia.org/wiki/Coconut_crab |
| The Japanese spider crab reaches 3.7 meters from claw to claw. | https://en.wikipedia.org/wiki/Japanese_spider_crab |
| About 43 million red crabs once lived on Christmas Island. Every year they all walk to the sea to lay their eggs. | https://en.wikipedia.org/wiki/Christmas_Island_red_crab |
| A male fiddler crab has one giant claw. If he loses it, a new one grows. | https://en.wikipedia.org/wiki/Fiddler_crab |
| Scientists made logic gates from swarms of living soldier crabs, first in a computer model and then in real experiments. | https://arxiv.org/abs/1204.1749 |
| The pom-pom crab carries a sea anemone in each claw. It uses them like boxing gloves. | https://en.wikipedia.org/wiki/Lybia_(crab) |
| Decorator crabs stick plants and small animals to their shell, so that nobody sees them. | https://en.wikipedia.org/wiki/Decorator_crab |
| The yeti crab has furry claws. It lives next to hot springs on the floor of the ocean, and bacteria live in its fur. | https://en.wikipedia.org/wiki/Kiwa_hirsuta |
| Ghost crabs can growl. They do it with the teeth in their stomach. | https://en.wikipedia.org/wiki/Ghost_crab |
| The shell of the Heikegani crab looks like the face of an angry samurai. | https://en.wikipedia.org/wiki/Heikegani |
| Horseshoe crabs have blue blood. But they are no crabs. Spiders are closer to them. | https://en.wikipedia.org/wiki/Horseshoe_crab |
| Most crabs run sideways. Some walk forwards, and some can swim. | https://en.wikipedia.org/wiki/Crab |
