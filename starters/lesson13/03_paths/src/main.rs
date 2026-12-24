mod workshop {
    const BASE_HEAT: u32 = 500;

    pub mod forge {
        pub fn heat() -> u32 {
            super::BASE_HEAT * 2
        }
    }

    pub mod storage {
        pub fn heat_report() -> String {
            format!("forge at {}", forge::heat())
        }
    }
}

use workshop::storage;

fn main() {
    println!("{}", storage::heat_report());
}
