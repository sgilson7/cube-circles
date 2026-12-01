//! Where everything sits: people in circles, circles at the corners of a
//! cube, cubes round a ring, rings at the corners of the cube of rings
//! (CC-1, CC-2, CC-7, CC-8, CC-9; DESIGN.md, Layout).
//!
//! Every place is a whole number. A circle's number is
//! `((ring * cubes) + cube) * 8 + corner`, and a corner is `x + 2y + 4z` for
//! its position in {0,1}³, so two corners share a cube edge when their
//! numbers differ in one bit. A person's number is `circle * people + member`.

use serde::{Deserialize, Serialize};

/// Corners of a cube, and rings in the cube of rings.
pub const CORNERS: u32 = 8;
/// Rings in the cube of rings: one at each corner.
pub const RINGS: u32 = 8;

/// The 12 edges of a cube, as pairs of corners that differ in one bit.
pub fn cube_edges() -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for a in 0..CORNERS {
        for bit in [1, 2, 4] {
            if a & bit == 0 {
                out.push((a, a | bit));
            }
        }
    }
    out
}

/// The three corners that share an edge with `corner`.
pub fn corner_neighbours(corner: u32) -> [u32; 3] {
    [corner ^ 1, corner ^ 2, corner ^ 4]
}

/// Which level a link joins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinkKind {
    /// An edge of a cube.
    Cube,
    /// Neighbouring cubes of a ring, between their contact circles.
    Ring,
    /// An edge of the cube of rings, between the rings' contact cubes'
    /// contact circles.
    Top,
}

/// One link for one week: two circles that make required purchases from
/// each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Link {
    pub a: u32,
    pub b: u32,
    pub kind: LinkKind,
}

/// The size of the world. Rings are always 8; the rest are settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Layout {
    pub people: u32,
    pub cubes: u32,
}

impl Layout {
    pub fn circles(&self) -> u32 {
        RINGS * self.cubes * CORNERS
    }
    pub fn persons(&self) -> u32 {
        self.circles() * self.people
    }
    pub fn all_cubes(&self) -> u32 {
        RINGS * self.cubes
    }
    pub fn circle(&self, ring: u32, cube: u32, corner: u32) -> u32 {
        ((ring * self.cubes) + cube) * CORNERS + corner
    }
    pub fn ring_of(&self, circle: u32) -> u32 {
        circle / (self.cubes * CORNERS)
    }
    /// The cube's number among all cubes (ring * cubes + cube).
    pub fn cube_of(&self, circle: u32) -> u32 {
        circle / CORNERS
    }
    /// The cube's place in its ring.
    pub fn cube_in_ring(&self, circle: u32) -> u32 {
        (circle / CORNERS) % self.cubes
    }
    pub fn corner_of(&self, circle: u32) -> u32 {
        circle % CORNERS
    }
    pub fn person(&self, circle: u32, member: u32) -> u32 {
        circle * self.people + member
    }
    pub fn circle_of_person(&self, person: u32) -> u32 {
        person / self.people
    }

    /// This week's DRI in every circle (CC-Q6: weekly at every level).
    pub fn dri_member(&self, week: u32) -> u32 {
        week % self.people
    }
    /// This week's contact circle of every cube, as a corner.
    pub fn contact_corner(&self, week: u32) -> u32 {
        week % CORNERS
    }
    /// This week's contact cube of every ring, as a place in the ring.
    pub fn contact_cube(&self, week: u32) -> u32 {
        week % self.cubes
    }

    /// Every link of one week: the cube edges, then the ring links, then the
    /// edges of the cube of rings.
    pub fn links(&self, week: u32) -> Vec<Link> {
        let corners = vec![self.contact_corner(week); self.all_cubes() as usize];
        let cubes = [self.contact_cube(week); RINGS as usize];
        self.links_with(&corners, &cubes)
    }

    /// The links for any choice of contacts (T8, research only): `corners`
    /// gives each cube's contact circle as a corner (one per cube, by cube
    /// number) and `contact_cubes` each ring's contact cube. The published
    /// schedule is the case where every cube shares one corner and every
    /// ring one cube, both set by the week (`links`).
    pub fn links_with(&self, corners: &[u32], contact_cubes: &[u32]) -> Vec<Link> {
        let mut out = Vec::new();
        let edges = cube_edges();
        for cube in 0..self.all_cubes() {
            for &(x, y) in &edges {
                out.push(Link {
                    a: cube * CORNERS + x,
                    b: cube * CORNERS + y,
                    kind: LinkKind::Cube,
                });
            }
        }
        let contact =
            |ring: u32, cube: u32| self.circle(ring, cube, corners[(ring * self.cubes + cube) as usize]);
        for ring in 0..RINGS {
            for cube in 0..self.cubes {
                out.push(Link {
                    a: contact(ring, cube),
                    b: contact(ring, (cube + 1) % self.cubes),
                    kind: LinkKind::Ring,
                });
            }
        }
        for &(x, y) in &edges {
            out.push(Link {
                a: contact(x, contact_cubes[x as usize]),
                b: contact(y, contact_cubes[y as usize]),
                kind: LinkKind::Top,
            });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFAULT: Layout = Layout { people: 8, cubes: 8 };

    #[test]
    fn a_cube_has_twelve_edges_and_every_corner_three() {
        let edges = cube_edges();
        assert_eq!(edges.len(), 12);
        for c in 0..CORNERS {
            assert_eq!(edges.iter().filter(|(a, b)| *a == c || *b == c).count(), 3);
        }
        // corner 5 is (1, 0, 1): its neighbours are (0,0,1)=4, (1,1,1)=7, (1,0,0)=1
        assert_eq!(corner_neighbours(5), [4, 7, 1]);
    }

    #[test]
    fn the_default_cube_of_rings_holds_the_hand_worked_counts() {
        // 8 rings x 8 cubes x 8 circles = 512; x 8 people = 4,096
        assert_eq!(DEFAULT.circles(), 512);
        assert_eq!(DEFAULT.persons(), 4096);
        // 64 cubes x 12 = 768, 8 rings x 8 = 64, 12 top: 844 links
        let links = DEFAULT.links(0);
        assert_eq!(links.len(), 844);
        assert_eq!(links.iter().filter(|l| l.kind == LinkKind::Cube).count(), 768);
        assert_eq!(links.iter().filter(|l| l.kind == LinkKind::Ring).count(), 64);
        assert_eq!(links.iter().filter(|l| l.kind == LinkKind::Top).count(), 12);
    }

    #[test]
    fn circle_numbers_go_both_ways() {
        // ring 2, cube 5, corner 3: ((2*8)+5)*8+3 = 171
        let c = DEFAULT.circle(2, 5, 3);
        assert_eq!(c, 171);
        assert_eq!(DEFAULT.ring_of(c), 2);
        assert_eq!(DEFAULT.cube_in_ring(c), 5);
        assert_eq!(DEFAULT.cube_of(c), 21);
        assert_eq!(DEFAULT.corner_of(c), 3);
        assert_eq!(DEFAULT.person(c, 4), 171 * 8 + 4);
        assert_eq!(DEFAULT.circle_of_person(171 * 8 + 4), 171);
    }

    #[test]
    fn every_cube_in_a_ring_has_two_ring_neighbours_in_a_week() {
        let links = DEFAULT.links(3);
        let corner = DEFAULT.contact_corner(3);
        for ring in 0..RINGS {
            for cube in 0..8 {
                let c = DEFAULT.circle(ring, cube, corner);
                let n = links
                    .iter()
                    .filter(|l| l.kind == LinkKind::Ring && (l.a == c || l.b == c))
                    .count();
                assert_eq!(n, 2, "ring {ring} cube {cube}");
            }
        }
    }

    #[test]
    fn in_eight_weeks_each_member_is_dri_once_and_each_cube_is_contact_once() {
        for start in [0, 5, 13] {
            let mut dri = [0; 8];
            let mut contact = [0; 8];
            let mut corner = [0; 8];
            for w in start..start + 8 {
                dri[DEFAULT.dri_member(w) as usize] += 1;
                contact[DEFAULT.contact_cube(w) as usize] += 1;
                corner[DEFAULT.contact_corner(w) as usize] += 1;
            }
            assert_eq!(dri, [1; 8]);
            assert_eq!(contact, [1; 8]);
            assert_eq!(corner, [1; 8]);
        }
    }

    #[test]
    fn any_contacts_keep_the_link_counts_and_the_published_ones_match_links() {
        // every cube on corner 3 and every ring on cube 3 is week 11's
        // published schedule (11 mod 8 = 3 for both)
        let same = DEFAULT.links_with(&[3; 64], &[3; 8]);
        assert_eq!(same, DEFAULT.links(11));
        // cube k's contact corner k mod 8, ring r's contact cube 7 - r
        let corners: Vec<u32> = (0..64).map(|k| k % 8).collect();
        let cubes: Vec<u32> = (0..8).map(|r| 7 - r).collect();
        let l = DEFAULT.links_with(&corners, &cubes);
        assert_eq!(l.len(), 844);
        // ring 0's link from cube 0 (corner 0) to cube 1 (corner 1): 0 and 9
        let ring: Vec<&Link> = l.iter().filter(|k| k.kind == LinkKind::Ring).collect();
        assert_eq!((ring[0].a, ring[0].b), (0, 9));
        // the top edge (0, 1) joins ring 0's cube 7 (circle 7*8 + 7 = 63) and
        // ring 1's cube 6 (cube number 14, corner 6: 14*8 + 6 = 118)
        let top: Vec<&Link> = l.iter().filter(|k| k.kind == LinkKind::Top).collect();
        assert_eq!((top[0].a, top[0].b), (63, 118));
    }

    #[test]
    fn top_links_join_the_contact_circles_of_the_contact_cubes() {
        // week 10: contact corner 10 mod 8 = 2, contact cube 10 mod 8 = 2;
        // the top edge (0, 1) joins circle(0, 2, 2) = 18 and circle(1, 2, 2) = 82
        let top: Vec<Link> = DEFAULT
            .links(10)
            .into_iter()
            .filter(|l| l.kind == LinkKind::Top)
            .collect();
        assert_eq!((top[0].a, top[0].b), (18, 82));
    }
}
