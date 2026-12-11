use std::collections::{HashMap, HashSet};

use std::ops::{Add, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Vec2 {
    x: i64,
    y: i64,
}

impl Add for Vec2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Vec2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LinearTransform {
    Identity,
    Rot90,
    Rot180,
    Rot270,
    FlipX,
    FlipY,
    FlipDiag,
    FlipAntiDiag,
}

impl LinearTransform {
    const ALL: [Self; 8] = [
        Self::Identity,
        Self::Rot90,
        Self::Rot180,
        Self::Rot270,
        Self::FlipX,
        Self::FlipY,
        Self::FlipDiag,
        Self::FlipAntiDiag,
    ];

    fn apply(self, v: Vec2) -> Vec2 {
        match self {
            Self::Identity => v,
            Self::Rot90 => Vec2 { x: -v.y, y: v.x },
            Self::Rot180 => Vec2 { x: -v.x, y: -v.y },
            Self::Rot270 => Vec2 { x: v.y, y: -v.x },
            Self::FlipX => Vec2 { x: -v.x, y: v.y },
            Self::FlipY => Vec2 { x: v.x, y: -v.y },
            Self::FlipDiag => Vec2 { x: v.y, y: v.x },
            Self::FlipAntiDiag => Vec2 { x: -v.y, y: -v.x },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RigidTransform {
    linear: LinearTransform,
    offset: Vec2,
}

impl RigidTransform {
    fn apply(self, v: Vec2) -> Vec2 {
        let vv = self.linear.apply(v);
        Vec2 {
            x: vv.x + self.offset.x,
            y: vv.y + self.offset.y,
        }
    }
}

fn find_rigid_transforms(pairs: &[(Vec2, Vec2)]) -> Vec<RigidTransform> {
    let Some(&(first_src, first_dst)) = pairs.first() else {
        return Vec::new();
    };

    LinearTransform::ALL
        .into_iter()
        .filter_map(|linear| {
            let vr = linear.apply(first_src);
            let candidate = RigidTransform {
                linear,
                offset: Vec2 {
                    x: first_dst.x - vr.x,
                    y: first_dst.y - vr.y,
                },
            };

            pairs[1..]
                .iter()
                .all(|&(src, dst)| candidate.apply(src) == dst)
                .then_some(candidate)
        })
        .collect()
}

fn main() -> Result<(), std::io::Error> {
    let mut connections = HashMap::new();

    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        let mut s = line.split("-");
        let a = s.next().unwrap().parse::<usize>().unwrap();
        let bs = s.next().unwrap().split(",");
        for b in bs {
            let b = b.parse::<usize>().unwrap();
            connections.entry(a).or_insert_with(HashSet::new).insert(b);
            connections.entry(b).or_insert_with(HashSet::new).insert(a);
        }
    }
    dbg!(connections.len());
    dbg!((connections.len() as f64).sqrt());

    // part 1
    {
        let mut prev_visited = HashSet::new();
        let mut visited = HashSet::new();
        for &node in connections.keys() {
            if connections.get(&node).unwrap().len() == 3 {
                visited.insert(node);
            }
        }

        println!("initial visited: {}", visited.len());

        while visited.len() != 1 {
            let mut new_visited = HashSet::new();
            for &node in &visited {
                for &neighbor in &connections[&node] {
                    if !prev_visited.contains(&neighbor) {
                        new_visited.insert(neighbor);
                    }
                }
            }
            prev_visited = visited;
            visited = new_visited;
            println!("visited: {}", visited.len());
        }
        dbg!(*visited.iter().next().unwrap());
    }

    // part 2
    {
        // light with ID 1 goes at coordinates 47,30
        let coord_1 = Vec2 { x: 47, y: 30 };
        // light with ID 2 goes at coordinates 29,59
        let coord_2 = Vec2 { x: 29, y: 59 };
        // light with ID 3 goes at coordinates 56,35
        let coord_3 = Vec2 { x: 56, y: 35 };
        // what are the coordinates of the light with ID 2026?

        // set corner at 0,0
        let corner = {
            let mut corner = None;
            for &node in connections.keys() {
                if connections.get(&node).unwrap().len() == 2 {
                    corner = Some(node);
                    break;
                }
            }
            corner.unwrap()
        };
        let mut coordinates = HashMap::new();
        coordinates.insert(corner, Vec2 { x: 0, y: 0 });

        // expand through diagonals
        let mut prev_diagonal = HashSet::new();
        prev_diagonal.insert(corner);
        let mut diagonal = HashSet::new();
        let mut direction = 0;
        for &node in &connections[&corner] {
            let dir = if direction == 0 {
                Vec2 { x: 1, y: 0 }
            } else {
                Vec2 { x: 0, y: 1 }
            };
            coordinates.insert(node, dir);
            direction += 1;

            diagonal.insert(node);
        }

        println!(
            "initial prev_diagonal: {} diagonal: {}",
            prev_diagonal.len(),
            diagonal.len()
        );

        while diagonal.len() > 0 {
            let mut new_diagonal = HashSet::new();
            for &node in &diagonal {
                for &neighbor in &connections[&node] {
                    if !prev_diagonal.contains(&neighbor) {
                        new_diagonal.insert(neighbor);

                        // assign coordinates
                        let neighbor_coords = connections
                            .get(&neighbor)
                            .unwrap()
                            .intersection(&diagonal)
                            .into_iter()
                            .map(|&n| coordinates[&n])
                            .collect::<Vec<_>>();
                        if neighbor_coords.len() == 1 {
                            if neighbor_coords[0].x != 0 {
                                coordinates.insert(
                                    neighbor,
                                    Vec2 {
                                        x: neighbor_coords[0].x + 1,
                                        y: 0,
                                    },
                                );
                            } else {
                                coordinates.insert(
                                    neighbor,
                                    Vec2 {
                                        x: 0,
                                        y: neighbor_coords[0].y + 1,
                                    },
                                );
                            }
                        } else if neighbor_coords.len() == 2 {
                            coordinates.insert(
                                neighbor,
                                Vec2 {
                                    x: neighbor_coords[0].x.max(neighbor_coords[1].x),
                                    y: neighbor_coords[0].y.max(neighbor_coords[1].y),
                                },
                            );
                        } else {
                            panic!(
                                "Unexpected number of neighbor coordinates: {}",
                                neighbor_coords.len()
                            );
                        }
                    }
                }
            }

            // next round
            prev_diagonal = diagonal;
            diagonal = new_diagonal;

            println!(
                "prev_diagonal: {} diagonal: {}",
                prev_diagonal.len(),
                diagonal.len()
            );
        }
        dbg!(&coordinates.len(), &connections.len());

        // compute coordinates in the specified other coordinates
        dbg!(coordinates[&1]);
        dbg!(coordinates[&2]);
        dbg!(coordinates[&3]);
        dbg!(coordinates[&2026]);

        let tf = find_rigid_transforms(&[
            (coordinates[&1], coord_1),
            (coordinates[&2], coord_2),
            (coordinates[&3], coord_3),
        ]);
        dbg!(&tf.len());
        let coord_2026 = tf[0].apply(coordinates[&2026]);
        dbg!(&coord_2026);
        dbg!(coord_2026.x * coord_2026.y);
    }

    Ok(())
}
