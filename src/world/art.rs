use super::sheet::{Part, hex, parts};
use std::collections::BTreeMap;
use std::iter::from_fn;
use std::str::FromStr;

const EYE: char = '@';
const MOUTH: char = '=';
const BODIES: &str = "Bodies";
const HATS: &str = "Hats";
const MONSTERS: &str = "Monsters";
const PROPS: &str = "Props";
const REEF: &str = "Reef";

pub type Drawing = Vec<String>;

#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    pub body: String,
    pub eyes: [char; 2],
    pub mouth: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Look {
    pub body: String,
    pub hat: String,
}

#[derive(Debug, Default)]
pub struct Art {
    drawings: BTreeMap<(String, String), Vec<Drawing>>,
    moods: BTreeMap<String, Face>,
    forms: Vec<(u32, Look)>,
    lands: BTreeMap<String, Land>,
}

pub type Land = [[u8; 3]; 2];

impl FromStr for Face {
    type Err = String;

    fn from_str(text: &str) -> Result<Face, String> {
        let bad = || format!("a face is a body, eyes and a mouth: {text}");
        let [body, eyes, mouth] = text.split_whitespace().collect::<Vec<_>>()[..] else { return Err(bad()) };
        let mut eyes = eyes.chars();
        let left = eyes.next().ok_or_else(bad)?;
        Ok(Face { body: body.into(), eyes: [left, eyes.next().unwrap_or(left)], mouth: mouth.into() })
    }
}

impl Face {
    pub fn hurt(&self) -> Face {
        Face { eyes: ['x', self.eyes[1]], ..self.clone() }
    }

    pub fn tame(&self) -> Face {
        Face { eyes: ['^'; 2], ..self.clone() }
    }

    pub fn mini(&self) -> String {
        let mouth = self.mouth.chars().nth(self.mouth.chars().count() / 2).unwrap_or(' ');
        format!("({}{mouth}{})", self.eyes[0], self.eyes[1])
    }

    fn put_on(&self, drawing: &[String]) -> Drawing {
        let mut eyes = self.eyes.iter().cycle();
        let mut row = |row: &String| {
            let mut signs = row.chars().peekable();
            let mut done = String::new();
            while let Some(sign) = signs.next() {
                match sign {
                    EYE => done.extend(eyes.next()),
                    MOUTH => {
                        let width = 1 + from_fn(|| signs.next_if_eq(&MOUTH)).count();
                        let mouth: String = self.mouth.chars().take(width).collect();
                        done += &format!("{mouth:^width$}");
                    }
                    other => done.push(other),
                }
            }
            done
        };
        drawing.iter().map(&mut row).collect()
    }
}

impl Art {
    pub fn read(text: &str) -> Result<Art, String> {
        let mut art = Art::default();
        for part in parts(text) {
            match part.chapter.as_str() {
                "Moods" => art.moods = part.rows().map(mood).collect::<Result<_, _>>()?,
                "Forms" => art.forms = part.rows().map(form).collect::<Result<_, _>>()?,
                "Lands" => art.lands = part.rows().map(land).collect::<Result<_, _>>()?,
                _ => art.add(part),
            }
        }
        Ok(art)
    }

    fn add(&mut self, part: Part) {
        let poses: Vec<Drawing> = part.codes().map(|code| code.lines().map(String::from).collect()).collect();
        if !poses.is_empty() {
            self.drawings.insert((part.chapter, part.name), poses);
        }
    }

    fn drawing(&self, chapter: &str, name: &str, pose: usize) -> &[String] {
        let poses = self.drawings.get(&(chapter.to_string(), name.to_string()));
        poses.map_or(&[], |poses| &poses[pose % poses.len()])
    }

    pub fn prop(&self, name: &str, pose: usize) -> &[String] {
        self.drawing(PROPS, name, pose)
    }

    pub fn swimmers(&self, kind: &str) -> Vec<&[Drawing]> {
        let is_it = |(chapter, name): &(String, String)| chapter == REEF && name.starts_with(kind);
        self.drawings.iter().filter(|(name, _)| is_it(name)).map(|(_, poses)| poses.as_slice()).collect()
    }

    pub fn land(&self, name: &str) -> Land {
        self.lands.get(name).copied().unwrap_or_default()
    }

    pub fn monster(&self, face: &Face) -> Drawing {
        face.put_on(self.drawing(MONSTERS, &face.body, 0))
    }

    pub fn look(&self, xp: u32, hat: &str) -> Look {
        let form = self.forms.iter().rfind(|(least, _)| xp >= *least).map(|(_, look)| look.clone()).unwrap_or_default();
        if self.drawing(HATS, hat, 0).is_empty() { form } else { Look { hat: hat.to_string(), ..form } }
    }

    pub fn hats(&self) -> impl Iterator<Item = &str> {
        self.drawings.keys().filter(|(chapter, _)| chapter == HATS).map(|(_, name)| name.as_str())
    }

    pub fn form_hats(&self, xp: u32) -> impl Iterator<Item = &str> {
        self.forms.iter().filter(move |(least, _)| xp >= *least).map(|(_, look)| look.hat.as_str())
    }

    pub fn hat(&self, name: &str) -> Drawing {
        self.drawing(HATS, name, 0).to_vec()
    }

    pub fn crab(&self, look: &Look, mood: &str, pose: usize) -> Drawing {
        let plain = self.drawing(BODIES, &look.body, pose);
        let body = self.moods.get(mood).map_or(plain.to_vec(), |face| face.put_on(plain));
        let hat = self.drawing(HATS, &look.hat, 0);
        let gap = " ".repeat(width(&body).saturating_sub(width(hat)) / 2);
        hat.iter().map(|row| format!("{gap}{row}")).chain(body).collect()
    }
}

pub fn width(drawing: &[String]) -> usize {
    drawing.iter().map(|row| row.chars().count()).max().unwrap_or(0)
}

fn mood(row: &[String]) -> Result<(String, Face), String> {
    let [name, eyes, mouth] = row else { return Err(format!("a mood has 3 cells: {}", row.join(" | "))) };
    Ok((name.clone(), format!("crab {eyes} {mouth}").parse()?))
}

fn land(row: &[String]) -> Result<(String, Land), String> {
    let bad = || format!("a land is a name and two colors: {}", row.join(" | "));
    let [name, light, dark] = row else { return Err(bad()) };
    Ok((name.clone(), [hex(light).ok_or_else(bad)?, hex(dark).ok_or_else(bad)?]))
}

fn form(row: &[String]) -> Result<(u32, Look), String> {
    let bad = || format!("a form is XP, a body and a hat: {}", row.join(" | "));
    let [xp, body, hat] = row else { return Err(bad()) };
    Ok((xp.parse().map_err(|_| bad())?, Look { body: body.clone(), hat: hat.clone() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDEST: usize = 17;
    const HIGHEST: usize = 6;

    fn art() -> &'static Art {
        &crate::world::open().unwrap().art
    }

    #[test]
    fn a_face_fills_its_body() {
        let face: Face = "ghost oO vv".parse().unwrap();
        let body = ["( @ @ )".to_string(), " \\===/ ".to_string()];
        assert_eq!(face.put_on(&body), ["( o O )", " \\vv / "]);
        assert_eq!((face.mini().as_str(), face.hurt().eyes, face.tame().eyes), ("(ovO)", ['x', 'O'], ['^', '^']));
        assert!("ghost oO".parse::<Face>().is_err());
    }

    #[test]
    fn every_drawing_fits_its_place() {
        let small = art().drawings.iter().filter(|((chapter, _), _)| chapter != PROPS);
        for ((chapter, name), poses) in small {
            for pose in poses {
                assert!(width(pose) <= WIDEST && pose.len() <= HIGHEST, "{chapter}: {name} is too big");
            }
        }
    }

    #[test]
    fn the_crab_grows_and_wears_its_hat() {
        let looks: Vec<Look> = art().forms.iter().map(|(xp, _)| art().look(*xp, "")).collect();
        assert!(looks.len() > 3 && looks.iter().all(|look| !art().crab(look, "calm", 0).is_empty()));
        assert!(looks.iter().all(|look| !art().drawing(HATS, &look.hat, 0).is_empty()), "a hat is missing");
        assert_eq!(art().look(0, "crown").hat, "crown");
        assert_eq!(art().look(0, "no such hat"), looks[0]);
        assert_ne!(art().crab(&looks[1], "calm", 0), art().crab(&looks[1], "hurt", 0));
        assert_ne!(art().crab(&looks[1], "calm", 0), art().crab(&looks[1], "calm", 1));
    }

    #[test]
    fn every_region_has_a_land() {
        let known = |name: &str| art().lands.contains_key(name);
        let world = crate::world::open().unwrap();
        assert!(world.regions().all(|region| known(&region.land)) && ["sea", "fog", "haze"].into_iter().all(known));
    }

    #[test]
    fn every_monster_has_a_face_of_its_own() {
        let world = crate::world::open().unwrap();
        let mut faces = BTreeMap::new();
        for beast in &world.beasts {
            let drawing = art().monster(&beast.face);
            assert!(!drawing.is_empty(), "{}: there is no body {}", beast.code, beast.face.body);
            if let Some(other) = faces.insert(drawing, &beast.code) {
                panic!("{} looks like {other}", beast.code);
            }
        }
    }
}
