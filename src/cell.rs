use eframe::egui::Color32;

#[derive(Clone, Copy, Debug)]
pub struct Soil {
    stage: i32,
    step: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Grass {
    stage: i32,
    step: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Herbivore {
    energy: i32,
    step: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Carnivore {
    energy: i32, 
    step: i32,
}

impl Soil {
    fn new() -> Self {
        Self { stage: 0, step: 1 }
    }
}

impl Grass {
    fn new() -> Self {
        Self { stage: 0, step: 1 }
    }
}

impl Herbivore {
    fn new(energy: i32) -> Self {
        Self { energy: energy, step: -1 }
    }
}

impl Carnivore {
    fn new(energy: i32) -> Self {
        Self { energy: energy, step: -1 }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Cell {
    Soil(Soil),
    Grass(Grass),
    Herbivore(Herbivore),
    Carnivore(Carnivore),
    Water,
}

impl Cell {
    pub const ID_SOIL: usize = 0;
    pub const ID_GRASS: usize = 1;
    pub const ID_HERBIVORE: usize = 2;
    pub const ID_CARNIVORE: usize = 3;
    pub const ID_WATER: usize = 4;
    pub const COLOR_SOIL: Color32 = Color32::from_rgb(205, 133, 63);
    pub const COLOR_GRASS: Color32 = Color32::GREEN;
    pub const COLOR_HERBIVORE: Color32 = Color32::WHITE;
    pub const COLOR_CARNIVORE: Color32 = Color32::RED;
    pub const COLOR_WATER: Color32 = Color32::BLUE;

    pub fn new_soil() -> Self {
        Cell::Soil(Soil::new())
    }

    pub fn new_grass() -> Self {
        Cell::Grass(Grass::new())
    }

    pub fn new_herbivore(energy: i32) -> Self {
        Cell::Herbivore(Herbivore::new(energy))
    }

    pub fn new_carnivore(energy: i32) -> Self {
        Cell::Carnivore(Carnivore::new(energy))
    }

    pub fn new_water() -> Self {
        Cell::Water
    }

    pub fn count() -> usize {
        5
    }

    pub fn id(&self) -> usize {
        match self {
            Cell::Soil(_) => Self::ID_SOIL,
            Cell::Grass(_) => Self::ID_GRASS,
            Cell::Herbivore(_) => Self::ID_HERBIVORE,
            Cell::Carnivore(_) => Self::ID_CARNIVORE,
            Cell::Water => Self::ID_WATER,
        }
    }

    pub fn id2cell(id: usize) -> Self {
        match id {
            Self::ID_SOIL => Self::new_soil(),      
            Self::ID_GRASS => Self::new_grass(),      
            Self::ID_HERBIVORE => Self::new_herbivore(10),
            Self::ID_CARNIVORE => Self::new_carnivore(5),
            Self::ID_WATER => Self::new_water(),    
            _ => Self::new_soil(),
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Cell::Soil(_) => "Soil",
            Cell::Grass(_) => "Grass",
            Cell::Herbivore(_) => "Herbivore",
            Cell::Carnivore(_) => "Carnivore",
            Cell::Water => "Water",
        }
    }

    pub fn get_value(&self) -> i32 {
        match self {
            Cell::Soil(s) => s.stage,
            Cell::Grass(g) => g.stage,
            Cell::Herbivore(h) => h.energy,
            Cell::Carnivore(c) => c.energy,
            Cell::Water => 0,
        }
    }

    pub fn update(&mut self) {
        match self {
            Cell::Soil(s) => {
                s.stage = (s.stage + s.step).min(10);
                if s.stage >= 10 {
                    *self = Cell::new_grass();
                }
            },
            Cell::Grass(g) => {
                g.stage = (g.stage + g.step).min(10)
            },
            Cell::Herbivore(h) => {
                h.energy = (h.energy + h.step).max(0);
                if h.energy <= 0 {
                    *self = Cell::new_soil();
                }
            },
            Cell::Carnivore(c) => {
                c.energy = (c.energy + c.step).max(0);
                if c.energy <= 0 {
                    *self = Cell::new_soil();
                }
            },
            Cell::Water => { },
        }
    }

    pub fn color(&self) -> Color32 {
        match self {
            Cell::Soil(_) => Self::COLOR_SOIL,
            Cell::Grass(_) => Self::COLOR_GRASS,
            Cell::Herbivore(_) => Self::COLOR_HERBIVORE,
            Cell::Carnivore(_) => Self::COLOR_CARNIVORE,
            Cell::Water => Self::COLOR_WATER,
        }
    }
}