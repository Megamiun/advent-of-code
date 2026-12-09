use crate::util::coordinates::{Diff, Index2D};
use crate::util::direction::Direction;
use itertools::Itertools;
use std::collections::HashMap;
use std::fmt::Display;
use std::hash::BuildHasher;
use std::ops::{Index, IndexMut};

pub const ADJACENCY_WITH_DIAGONALS: [Diff; 8] =
    [Diff(0, -1), Diff(1, 0), Diff(0, 1), Diff(-1, 0), Diff(-1, -1), Diff(1, 1), Diff(-1, 1), Diff(1, -1)];

#[derive(Clone)]
pub struct Bounded<T> {
    pub content: Vec<T>,
    pub height: usize,
    pub width: usize,
}

impl<T> Index<&Index2D> for Bounded<T> {
    type Output = T;

    fn index(&self, index: &Index2D) -> &Self::Output {
        &self.content[self.convert_to_inline_index(index).unwrap()]
    }
}

impl<T> Index<usize> for Bounded<T> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        &self.content[index]
    }
}

impl<T> IndexMut<&Index2D> for Bounded<T> {
    fn index_mut(&mut self, index: &Index2D) -> &mut Self::Output {
        let index = self.convert_to_inline_index(index).unwrap();
        &mut self.content[index]
    }
}

impl<T> IndexMut<usize> for Bounded<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.content[index]
    }
}

impl From<&[String]> for Bounded<char> {
    fn from(content: &[String]) -> Bounded<char> {
        let new_content = content.iter()
            .flat_map(|line| line.chars())
            .collect();

        Bounded {
            height: content.len(),
            width: content[0].len(),
            content: new_content,
        }
    }
}

impl<T> From<Vec<Vec<T>>> for Bounded<T> {
    fn from(content: Vec<Vec<T>>) -> Bounded<T> {
        Bounded {
            height: content.len(),
            width: content[0].len(),
            content: content.into_iter().flatten().collect_vec(),
        }
    }
}

impl<T> From<(Vec<T>, usize, usize)> for Bounded<T> {
    fn from(content: (Vec<T>, usize, usize)) -> Bounded<T> {
        Bounded {
            width: content.1,
            height: content.2,
            content: content.0,
        }
    }
}

impl<T: Copy> Bounded<T> {
    pub fn from_map(width: usize, height: usize, content: &HashMap<Index2D, T, impl BuildHasher>) -> Bounded<Option<T>> {
        let mut new_content = vec![None; width * height];

        for (Index2D(x, y), value) in content {
            new_content[(y * width) + x] = Some(*value);
        }

        Bounded { content: new_content, height, width }
    }

    pub fn of_size(width: usize, height: usize, default: &T) -> Bounded<T> {
        Bounded { content: vec![*default; width * height], height, width }
    }
}

impl<T: Clone> Bounded<T> {
    pub fn of_size_cloned(width: usize, height: usize, default: &T) -> Bounded<T> {
        Bounded { content: vec![default.clone(); width * height], height, width }
    }
}

impl<T: PartialEq + Copy> Bounded<Option<T>> {
    pub fn get_all_present_iter(&self) -> impl Iterator<Item=(Index2D, &T)> + '_ {
        self.content.iter().enumerate().filter_map(|(index, item)|
            Some((self.convert_to_index(index), item.as_ref()?))
        )
    }

    pub fn get_all_present(&self) -> Vec<(Index2D, &T)> {
        self.get_all_present_iter().collect()
    }
}

impl<T> Bounded<T> {
    pub fn create_from(map: &[String], get_cell: fn(char) -> T) -> Bounded<T> {
        let new_map = map.iter()
            .map(|line| line.chars().map(|c| get_cell(c)).collect_vec())
            .collect_vec();

        Bounded::from(new_map)
    }

    pub fn map_position<V, F>(&self, map_to: F) -> Bounded<V>
    where F: Fn(&Index2D, &T) -> V {
        Bounded {
            content: self.content.iter().enumerate()
                .map(|(pos, value)| map_to(&self.convert_to_index(pos), value))
                .collect_vec(),
            height: self.height,
            width: self.width,
        }
    }

    pub fn map<V, F>(&self, map_to: F) -> Bounded<V>
    where F: Fn(&T) -> V {
        Bounded {
            content: self.content.iter().map(&map_to).collect_vec(),
            height: self.height,
            width: self.width,
        }
    }

    pub fn get(&self, coord: &Index2D) -> Option<&T> {
        self.content.get(self.convert_to_inline_index(coord)?)
    }

    pub fn get_index(&self, coord: usize) -> Option<&T> {
        self.content.get(coord)
    }

    pub fn is_within(&self, Index2D(x, y): &Index2D) -> bool {
        *x < self.width && *y < self.height
    }

    pub fn find_adjacent_iter<'a>(&'a self, index: &'a Index2D) -> impl Iterator<Item=Index2D> + 'a {
        Direction::VALUES
            .iter()
            .filter_map(|dir| *index + dir)
            .filter(|adj| self.is_within(adj))
    }

    pub fn find_adjacent_with_content<'a>(&'a self, index: &'a Index2D) -> impl Iterator<Item=(Index2D, &'a T)> {
        Direction::VALUES.iter()
            .filter_map(|dir| *index + dir)
            .filter_map(|adj| Some((adj, self.get(&adj)?)))
    }

    pub fn find_adjacent_and_diagonal_with_content<'a>(&'a self, index: &'a Index2D) -> impl Iterator<Item=(Index2D, &'a T)> {
        ADJACENCY_WITH_DIAGONALS.iter()
            .filter_map(|dir| *index + dir)
            .filter_map(|adj| Some((adj, self.get(&adj)?)))
    }

    pub fn get_all_coordinates_iter(&self) -> impl Iterator<Item=Index2D> + '_ {
        (0..self.height).flat_map(|y|
            (0..self.width).map(move |x| Index2D(x, y)))
    }

    pub fn get_all_coordinates(&self) -> Vec<Index2D> {
        self.get_all_coordinates_iter().collect()
    }

    pub fn get_all_coordinates_with_content_iter(&self) -> impl Iterator<Item=(Index2D, &T)> {
        self.content.iter().enumerate().map(|(index, item)| {
            (self.convert_to_index(index), item)
        })
    }

    pub fn get_all_coordinates_with_content(&self) -> Vec<(Index2D, &T)> {
        self.get_all_coordinates_with_content_iter().collect()
    }

    pub fn print_by(&self, get_content: &dyn for<'b> Fn(&'b Index2D, &'b T) -> &'b str) {
        self.content.iter().enumerate().for_each(|(index, item)| {
            print!("{}", get_content(&self.convert_to_index(index), item));
            println!()
        })
    }

    pub fn convert_to_inline_index(&self, coord: &Index2D) -> Option<usize> {
        if self.is_within(coord) {
            Some((coord.1 * self.width) + coord.0)
        } else {
            None
        }
    }

    fn convert_to_index(&self, index: usize) -> Index2D {
        Index2D(index % self.width, index / self.width)
    }
}

impl <T: PartialEq> Bounded<T> {
    pub fn find_first(&self, item: &T) -> Option<Index2D> {
        self.find_all_iter(item).nth(0)
    }

    pub fn find_all_iter<'a>(&'a self, item: &'a T) -> impl Iterator<Item=Index2D> + 'a {
        self.content.iter().enumerate()
            .filter(|(_, curr)| **curr == *item)
            .map(|(index, _)| Index2D(index % self.width, index / self.width))
    }
}

impl <T: Display> Bounded<T> {
    pub fn print(&self) {
        for y in 0..self.height {
            for x in 0..self.width {
                print!("{}", self.content[(y * self.width) + x]);
            }
            println!()
        }
    }
}