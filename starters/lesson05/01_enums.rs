enum Terrain {
    Swamp,
    Forest,
    Mountain,
    River,
}

fn travel_cost(t: Terrain) -> u32 {
    match t {
        Terrain::Swamp => 3,
        Terrain::Forest => 2,
        Terrain::Mountain => 5,
    }
}

fn main() {
    let route = [Terrain::Forest, Terrain::Swamp, Terrain::River, Terrain::Mountain];
    let mut total = 0;
    for t in route {
        total += travel_cost(t);
    }
    println!("Total travel cost: {total}");

    let here = Terrain::Swamp;
    if here == Terrain::Swamp {
        println!("Squelch!");
    }
}
