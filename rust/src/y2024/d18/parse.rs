use crate::util::bounded::Bounded;
use crate::util::coordinates::Index2D;
use itertools::Itertools;

pub fn parse(line: &String) -> Index2D {
    if let [x, y] = line.split(",").collect_vec().as_slice() {
        Index2D(
            usize::from_str_radix(*x, 10).unwrap(),
            usize::from_str_radix(*y, 10).unwrap(),
        )
    } else {
        panic!("{line} can not be parsed to coordinate");
    }
}


impl Bounded<bool> {
    pub fn create_using(dimensions: usize, bytes: &[Index2D]) -> Bounded<bool> {
        let mut map = Bounded::of_size(dimensions, dimensions, &false);
        bytes.iter().for_each(|index| map[index] = true);

        map
    }
}