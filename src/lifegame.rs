use std::fs;
use std::fs::{File};
use std::io::{self, BufRead, BufReader, Write, BufWriter};
use std::path::Path;
use rand::Rng;
use image::{ImageResult, Rgba, RgbaImage};

use crate::cell::Cell;
use crate::lifegame_config::LifegameConfig;

pub struct Lifegame {
    height: usize,
    width: usize,
    cells: Vec<Vec<Cell>>,
    generation: i32,
    history: Vec<Vec<[f64; 2]>>,
    config: LifegameConfig,
}

impl Lifegame {
    pub fn new(height: usize, width: usize, generation: i32) -> Self {
        Lifegame {
            height,
            width,
            cells: vec![vec![Cell::new_soil(); width]; height],
            generation,
            history: vec![Vec::new(); Cell::count()],
            config: LifegameConfig::default(),
        }
    }

    pub fn reset(&mut self) {
        self.generation = 0;
        self.history = vec![Vec::new(); Cell::count()];
    }

    pub fn clear(&mut self) {
        self.reset();

        for y in 0..self.height {
            for x in 0..self.width {
                self.cells[y][x] = Cell::new_soil();
            }
        }
    }

    pub fn initialize(&mut self) {
        self.clear();

        let mut rng = rand::rng();

        let total_weight = self.config.weight_soil()
            + self.config.weight_grass()
            + self.config.weight_herbivore()
            + self.config.weight_carnivore()
            + self.config.weight_water();

        if total_weight == 0 {
            return;
        }

        for y in 0..self.height {
            for x in 0..self.width {
                let r: u32 = rng.random_range(0..total_weight);

                let mut threshold = 0;

                threshold += self.config.weight_soil();
                if r < threshold {
                    self.cells[y][x] = Cell::new_soil();
                    continue;
                }

                threshold += self.config.weight_grass();
                if r < threshold {
                    self.cells[y][x] = Cell::new_grass();
                    continue;
                }

                threshold += self.config.weight_herbivore();
                if r < threshold {
                    self.cells[y][x] = Cell::new_herbivore(rng.random_range(10..15));
                    continue;
                }

                threshold += self.config.weight_carnivore();
                if r < threshold {
                    self.cells[y][x] = Cell::new_carnivore(rng.random_range(5..10));
                    continue;
                }

                self.cells[y][x] = Cell::new_water();
            }
        }
    }

    pub fn load(&mut self, fp: Option<BufReader<File>>) {
        match fp {
            None => {
                self.initialize();
            }

            Some(reader) => {
                self.clear();

                for line in reader.lines().flatten() {
                    if let Some(rest) = line.strip_prefix("#generation=") {
                        if let Ok(generation) = rest.parse::<i32>() {
                            self.generation = generation;
                        }
                        continue;
                    }

                    if line.starts_with('#') || line.starts_with("x, y") {
                        continue;
                    }

                    let parts: Vec<&str> = line.split(',').collect();
                    if parts.len() == 4 {
                        if let (Ok(x), Ok(y), name, Ok(value)) = (parts[0].parse::<usize>(), parts[1].parse::<usize>(), parts[2], parts[3].parse::<i32>()) {
                            if x < self.width && y < self.height {
                                self.cells[y][x] = match name {
                                    "Soil" => Cell::new_soil(),
                                    "Grass" => Cell::new_grass(),
                                    "Herbivore" => Cell::new_herbivore(value),
                                    "Carnivore" => Cell::new_carnivore(value),
                                    "Water" => Cell::new_water(),
                                    _ => Cell::new_soil(),
                                };
                        }
                        }
                    }
                }
            }
        }
    }

    pub fn update(&mut self) {
        let mut rng = rand::rng();
        
        let mut next_cells = vec![vec![Cell::new_soil(); self.width]; self.height];
        for y in 0..self.height {
            for x in 0..self.width {
                let mut cell = self.cells[y][x];
                cell.update();

                let counts = self.count_adjacent_cells(x as isize, y as isize);
                let _soil_count = counts[Cell::ID_SOIL];
                let grass_count = counts[Cell::ID_GRASS];
                let herbivore_count = counts[Cell::ID_HERBIVORE];
                let carnivore_count = counts[Cell::ID_CARNIVORE];
                let _water_count = counts[Cell::ID_WATER];

                next_cells[y][x] = match cell {
                    Cell::Soil(_) => {
                       if grass_count >= 2 {
                            Cell::new_grass()
                        } else {
                            cell
                        }
                    },
                    Cell::Grass(_) => {
                        if herbivore_count >= 2 {
                            Cell::new_herbivore(rng.random_range(10..15))
                        } else {
                            cell
                        }
                    },
                    Cell::Herbivore(_) => {
                        if carnivore_count >= 2 {
                            Cell::new_carnivore(rng.random_range(5..10))
                        } else if herbivore_count >= 4 {
                            Cell::new_soil()
                        } else {
                            cell
                        }
                    },
                    Cell::Carnivore(_) => {
                        if carnivore_count >= 4 {
                            Cell::new_soil()
                        } else {
                            cell
                        }
                    },
                    Cell::Water => {
                        cell
                    },
                }
            }
        }
        self.cells = next_cells;
        self.generation += 1;

        let x = self.generation() as f64;
        let counts = self.count_cells();
        let grass_count = counts[Cell::ID_GRASS];
        let herbivore_count = counts[Cell::ID_HERBIVORE];
        let carnivore_count = counts[Cell::ID_CARNIVORE];
        self.history[Cell::ID_GRASS].push([x, grass_count as f64]);
        self.history[Cell::ID_HERBIVORE].push([x, herbivore_count as f64]);
        self.history[Cell::ID_CARNIVORE].push([x, carnivore_count as f64]);
    }

    pub fn save_csv(&self) -> io::Result<()> {
        let generation = self.generation;

        if generation >= 10000 {
            return Ok(());
        }

        let root_dir = "save";
        let sub_dir = "save_csv";
        let dir_path = Path::new(root_dir).join(sub_dir);
        fs::create_dir_all(&dir_path)?;
        let filename: String = format!("gen{:>04}.csv", generation);
        let path = dir_path.join(filename);
        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);

        writeln!(writer, "#generation={}", generation)?;
        writeln!(writer, "x,y,name,value")?;

        for y in 0..self.height {
            for x in 0..self.width {
                let cell = self.cells[y][x];
                let name = cell.name();
                let value = cell.get_value();
                writeln!(writer, "{},{},{},{}", x, y, name, value).unwrap();
            }
        }
        writer.flush()?;
        Ok(())
    }

    pub fn save_image(&self, cell_size: u32) -> ImageResult<()> {
        let generation = self.generation;

        if generation >= 10000 {
            return Ok(());
        }

        let root_dir = "save";
        let sub_dir = "save_image";
        let dir_path = Path::new(root_dir).join(sub_dir);
        fs::create_dir_all(&dir_path)?;
        let filename: String = format!("gen{:>04}.png", generation);
        let path = dir_path.join(filename);

        let width = self.width as u32;
        let height = self.height as u32;
        let image_width = width * cell_size;
        let image_height = height * cell_size;
        let mut buffer = RgbaImage::new(image_width, image_height);

        for y in 0..height {
            for x in 0..width {
                let cell = self.cells[y as usize][x as usize];
                let color = cell.color();
                let pixel = Rgba([color.r(), color.g(), color.b(), 255]);
                
                for dy in 0..cell_size {
                    for dx in 0..cell_size {
                        buffer.put_pixel(x * cell_size + dx, y * cell_size + dy, pixel);
                    }
                }
            }
        }

        buffer.save(path)
    }

    pub fn count_cells(&self) -> Vec<i32> {
        let mut counts = vec![0i32; Cell::count()];
        for y in 0..self.height {
            for x in 0..self.width {
                let cell = self.cells[y][x];
                let id = cell.id();
                counts[id] += 1;
            }
        }
        counts
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn cells(&self) -> &Vec<Vec<Cell>> {
        &self.cells
    }

    pub fn generation(&self) -> i32 {
        self.generation
    }

    pub fn history_grass(&self) -> &Vec<[f64; 2]> {
        &self.history[Cell::ID_GRASS]
    }

    pub fn history_herbivore(&self) -> &Vec<[f64; 2]> {
        &self.history[Cell::ID_HERBIVORE]
    }

    pub fn history_carnivore(&self) -> &Vec<[f64; 2]> {
        &self.history[Cell::ID_CARNIVORE]
    }

    pub fn config_mut(&mut self) -> &mut LifegameConfig {
        &mut self.config
    }

    pub fn set_cell(&mut self, x: usize, y: usize, id: usize) {
        if y < self.height() && x < self.width() {
            self.cells[y][x] = Cell::id2cell(id);
        }
    }

    fn count_adjacent_cells(&self, x: isize, y: isize) -> Vec<i32> {
        let mut count = vec![0; Cell::count()];
        
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dy == 0 && dx == 0 { continue };
                let ny = y + dy;
                let nx = x + dx;
                if ny >= 0 && ny < self.height as isize && nx >= 0 && nx < self.width as isize {
                    let adjacent_cell = self.cells[ny as usize][nx as usize];
                    let id = adjacent_cell.id();
                        count[id] += 1;
                }
            }
        }
        count
    }
}