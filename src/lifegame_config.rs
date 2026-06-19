#[derive(Clone, Copy, Debug)]
pub struct LifegameConfig {
    weight_soil: u32,
    weight_grass: u32,
    weight_herbivore: u32,
    weight_carnivore: u32,
    weight_water: u32,
}

impl Default for LifegameConfig {
    fn default() -> Self {
        Self {
            weight_soil: 25,
            weight_grass: 60,
            weight_herbivore: 10,
            weight_carnivore: 5,
            weight_water: 0,
        }
    }
}

impl LifegameConfig {
    pub fn weight_soil(&self) -> u32 {
        self.weight_soil
    }

    pub fn weight_grass(&self) -> u32 {
        self.weight_grass
    }

    pub fn weight_herbivore(&self) -> u32 {
        self.weight_herbivore
    }

    pub fn weight_carnivore(&self) -> u32 {
        self.weight_carnivore
    }

    pub fn weight_water(&self) -> u32 {
        self.weight_water
    }

    pub fn weight_soil_mut(&mut self) -> &mut u32 {
        &mut self.weight_soil
    }

    pub fn weight_grass_mut(&mut self) -> &mut u32 {
        &mut self.weight_grass
    }

    pub fn weight_herbivore_mut(&mut self) -> &mut u32 {
        &mut self.weight_herbivore
    }

    pub fn weight_carnivore_mut(&mut self) -> &mut u32 {
        &mut self.weight_carnivore
    }

    pub fn weight_water_mut(&mut self) -> &mut u32 {
        &mut self.weight_water
    }
}