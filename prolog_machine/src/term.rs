use alloc::vec;
use alloc::vec::Vec;
use core::ops::ControlFlow;

use either::Either;
use hashbrown::HashMap;

use self::cell::con;
use crate::{Addr, Cell, Machine};
use crate::{addr, cell};

impl Machine {
    // Cell
    // pub fn term_copy(&mut self, deep: bool, a0: Addr) -> Cell {
    //     use hashbrown::HashSet;

    //     let a = self.deref(a0);
    //     let mut cell = {
    //         let cell = *self.store(a);
    //         match cell.tag() {
    //             cell::Ref => {
    //                 let h = self.h;
    //                 let cell = cell::from_ref(addr::heap(h));
    //                 self.heap.push(cell);
    //                 self.h += 1;
    //                 return cell;
    //             }
    //             cell::Con => return cell,
    //             cell::Lis | cell::Str => {
    //                 if !deep && self.is_ground(a) {
    //                     return cell;
    //                 } else {
    //                     cell::from_ref(a)
    //                 }
    //             }
    //         }
    //     };
    //     let ss = |start, size| start..start + size;
    //     let mut stack = Vec::new();
    //     let mut refs = HashMap::new();
    //     let mut visited = HashSet::new();
    //     let mut strs = HashMap::new();
    //     let mut pdl = vec![a];
    //     let h = self.h;
    //     loop {
    //         match stack.last_mut() {
    //             Some((arity, _)) => {
    //                 if *arity == 0 {
    //                     let h = self.h;
    //                     let (_, a) = stack.pop().unwrap();
    //                     let _cell = *self.store(a);
    //                     let (arity, addrs) = match _cell.tag() {
    //                         cell::Ref | cell::Con => unreachable!(),
    //                         cell::Lis => {
    //                             let i = _cell.value() as usize;
    //                             let arity = 2;
    //                             if !deep
    //                                 && !ss(i, arity).map(addr::heap).any(|a| {
    //                                     let a = self.deref(a);
    //                                     let cell = *self.store(a);
    //                                     match cell.tag() {
    //                                         cell::Ref => true,
    //                                         cell::Con => false,
    //                                         cell::Lis | cell::Str => {
    //                                             strs.contains_key(&a)
    //                                         }
    //                                     }
    //                                 })
    //                             {
    //                                 continue;
    //                             }
    //                             cell = cell::from_lis(h);
    //                             strs.insert(a, cell);
    //                             (arity, ss(i, arity).map(addr::heap))
    //                         }
    //                         cell::Str => {
    //                             let i = _cell.value() as usize;
    //                             let pi = {
    //                                 let _cell = self.heap[i];
    //                                 debug_assert_eq!(_cell.tag(), cell::Con);
    //                                 let c =
    //                                     unsafe { con::from_raw(_cell.value()) };
    //                                 debug_assert_eq!(c.tag(), con::Atom);
    //                                 unsafe { con::pi::from_raw(c.value()) }
    //                             };
    //                             let arity = *pi.arity() as usize;
    //                             if !deep
    //                                 && !ss(i + 1, arity).map(addr::heap).any(
    //                                     |a| {
    //                                         let a = self.deref(a);
    //                                         let cell = *self.store(a);
    //                                         match cell.tag() {
    //                                             cell::Ref => true,
    //                                             cell::Con => false,
    //                                             cell::Lis | cell::Str => {
    //                                                 strs.contains_key(&a)
    //                                             }
    //                                         }
    //                                     },
    //                                 )
    //                             {
    //                                 continue;
    //                             }
    //                             cell = cell::from_str(h + 1);
    //                             strs.insert(a, cell);
    //                             self.heap.extend_from_slice(&[
    //                                 cell,
    //                                 cell::from_pi(pi),
    //                             ]);
    //                             self.h += 2;
    //                             (arity, ss(i + 1, arity).map(addr::heap))
    //                         }
    //                     };
    //                     debug_assert!(self.h + arity < cell::addr::MAX);
    //                     for a in addrs {
    //                         let a = self.deref(a);
    //                         let cell = *self.store(a);
    //                         let cell = match cell.tag() {
    //                             cell::Ref => {
    //                                 let h = self.h;
    //                                 *refs.entry(a).or_insert_with(|| {
    //                                     cell::from_ref(addr::heap(h))
    //                                 })
    //                             }
    //                             cell::Con => cell,
    //                             cell::Lis | cell::Str => match strs.get(&a) {
    //                                 Some(&cell) => cell,
    //                                 None => cell,
    //                             },
    //                         };
    //                         self.heap.push(cell);
    //                         self.h += 1;
    //                     }
    //                     continue;
    //                 } else {
    //                     *arity -= 1
    //                 }
    //             }
    //             None => (),
    //         }
    //         let a = match pdl.pop() {
    //             Some(a) => self.deref(a),
    //             None => break,
    //         };
    //         let _cell = *self.store(a);
    //         match _cell.tag() {
    //             cell::Ref | cell::Con => (),
    //             cell::Lis => {
    //                 if !visited.insert(a) {
    //                     continue;
    //                 }
    //                 let i = _cell.value() as usize;
    //                 let arity = 2;
    //                 stack.push((arity, a));
    //                 pdl.extend(ss(i, arity).map(addr::heap).rev());
    //             }
    //             cell::Str => {
    //                 if !visited.insert(a) {
    //                     continue;
    //                 }
    //                 let i = _cell.value() as usize;
    //                 let pi = {
    //                     let _cell = self.heap[i];
    //                     debug_assert_eq!(_cell.tag(), cell::Con);
    //                     let c = unsafe { con::from_raw(_cell.value()) };
    //                     debug_assert_eq!(c.tag(), con::Atom);
    //                     unsafe { con::pi::from_raw(c.value()) }
    //                 };
    //                 let arity = *pi.arity() as usize;
    //                 stack.push((arity, a));
    //                 pdl.extend(ss(i + 1, arity).map(addr::heap).rev());
    //             }
    //         }
    //     }
    //     self.heap[h..].iter_mut().for_each(|cell| match cell.tag() {
    //         cell::Ref => {
    //             let a = unsafe { addr::from_raw(cell.value()) };
    //             match strs.get(&a).copied() {
    //                 Some(cell0) => *cell = cell0,
    //                 None => (),
    //             }
    //         }
    //         _ => (),
    //     });
    //     // {
    //     //     use crate::debug::P;

    //     //     log::debug!(
    //     //         "copy0: {} {} {:?} {:?}",
    //     //         h,
    //     //         self.heap[h..].len(),
    //     //         P(&*self, &self.heap[h..]),
    //     //         P(&*self, cell)
    //     //     );
    //     // }
    //     cell
    // }

    // Cell
    pub fn term_copy0(&mut self, deep: bool, a0: Addr) -> Cell {
        // if deep {
        //     return self.term_copy0(deep, a0);
        // }
        // use core::cmp;

        let a0 = self.deref(a0);
        let mut cell0 = *self.store(a0);
        match cell0.tag() {
            cell::Ref => {
                let h = self.h;
                let cell = cell::from_ref(addr::heap(h));
                self.heap.push(cell);
                self.h += 1;
                return cell;
            }
            cell::Con => return cell0,
            cell::Lis | cell::Str => (),
        }
        assert!(self.h == self.heap.len());
        let mut size = 0;
        let mut refs = HashMap::new();
        let h = self.heap.len();
        // Functor arity.
        fn adicity(cell: Cell) -> usize {
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            match c.tag() {
                con::Flt | con::Int => 0,
                con::Atom => {
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    *pi.arity() as usize
                }
            }
        }
        // post-order coloring from left to right
        {
            // debug_assert!(!self.heap.iter().any(cell::is_flagged));
            fn mark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            unmark(&mut heap[root]);
            let (mut prev, mut curr, mut next) =
                (None, root, cell::hget(&heap[root]));
            // Marking Phase.
            'outer: loop {
                // Ascent
                'ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            if curr == i {
                                break 'ascent;
                            }
                            let hold = cell::hput(&mut heap[i], curr);
                            prev = Some(curr);
                            curr = i;
                            next = hold;
                            // continue 'ascent
                        }
                        cell::Con => break 'ascent,
                        cell::Lis => {
                            let i = next.unwrap();
                            let arity = 2;
                            // if heap[i..][..len].iter().all(|cell| {
                            //     cell::is_flagged(cell) || is_marked(cell)
                            // }) {
                            //     break 'ascent;
                            // }
                            match heap[i..][..arity].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    if j == 0 {
                                        mark(&mut heap[curr]);
                                    }
                                    let k = i + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => break 'ascent,
                            }
                            // continue 'ascent
                        }
                        cell::Str => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            cell::flag(&mut heap[i]);
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            match heap[i + 1..][..arity].iter().position(
                                |cell| {
                                    !cell::is_flagged(cell) && !is_marked(cell)
                                },
                            ) {
                                Some(j) => {
                                    let k = i + 1 + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => {
                                    // cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    break 'ascent;
                                }
                            }
                            // continue 'ascent
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    if !is_marked(&heap[curr]) {
                        if deep {
                            cell::mark(&mut heap[curr]);
                        } else {
                            let cell = heap[curr];
                            if let cell::Ref = cell.tag() {
                                let i = next.unwrap();
                                if curr == i {
                                    mark(&mut heap[i]);
                                }
                            }
                        }
                    }
                    if curr == root {
                        break 'outer;
                    }
                    let Some(p) = prev else { unreachable!() };
                    let cell = heap[p];
                    match cell.tag() {
                        cell::Ref => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            if !deep && is_marked(&heap[curr]) {
                                mark(&mut heap[p]);
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Con => unreachable!(),
                        cell::Lis => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            if is_marked(&heap[p]) {
                                unmark(&mut heap[p]);
                                curr += 1;
                                if true
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    let k = curr;
                                    curr = p;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                            }
                            curr -= 1;
                            // Count
                            {
                                let i = curr;
                                let arity = 2;
                                if deep {
                                    size += arity;
                                } else if heap[i..][..arity]
                                    .iter()
                                    .any(is_marked)
                                {
                                    mark(&mut heap[p]);
                                    size += arity;
                                }
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Str => {
                            let (i, arity) = heap[..curr]
                                .iter()
                                .enumerate()
                                .rev()
                                .find_map(|(i, &cell)| match cell.tag() {
                                    cell::Con => {
                                        let arity = adicity(cell);
                                        if arity > 0 {
                                            Some((i, arity))
                                        } else {
                                            None
                                        }
                                    }
                                    _ => None,
                                })
                                .unwrap();
                            let s = curr - (i + 1) + 1;
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            curr = p;
                            match heap[i + 1..][..arity]
                                .iter()
                                .skip(s)
                                .position(|cell| {
                                    true // str
                                        && !cell::is_flagged(cell)
                                        && !is_marked(cell)
                                }) {
                                Some(j) => {
                                    let k = i + 1 + s + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                                None => {
                                    // cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    // Count
                                    if deep {
                                        // mark(&mut heap[i - 1]);
                                        mark(&mut heap[i]);
                                        size += 2 + arity;
                                    } else if heap[i + 1..][..arity]
                                        .iter()
                                        .any(is_marked)
                                    {
                                        // mark(&mut heap[i - 1]);
                                        mark(&mut heap[i]);
                                        mark(&mut heap[p]);
                                        size += 2 + arity;
                                    }
                                    // Descent
                                    next = Some(i);
                                    curr = p;
                                    prev = cell::hget(&heap[curr]); /* leap of faith */
                                    // if hold != next {
                                    //     prev = hold;
                                    // } else {
                                    //     prev = None;
                                    // }
                                }
                            }
                            // continue 'descent
                        }
                    }
                }
            }
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            heap.truncate(h);
            debug_assert!(!heap.iter().any(cell::is_flagged));
        }
        log::debug!("copy_term/2: h {} size {}", h, size);
        {
            // debug_assert!(!self.heap.iter().any(cell::is_flagged));
            fn mark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                !cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            // unmark(&mut heap[root]);
            let (mut prev, mut curr, mut next) =
                (None, root, cell::hget(&heap[root]));
            // Marking Phase.
            'outer: loop {
                // Ascent
                'ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            if curr == i {
                                break 'ascent;
                            }
                            let hold = cell::hput(&mut heap[i], curr);
                            prev = Some(curr);
                            curr = i;
                            next = hold;
                            // continue 'ascent
                        }
                        cell::Con => break 'ascent,
                        cell::Lis => {
                            let i = next.unwrap();
                            let arity = 2;
                            // if heap[i..][..len].iter().all(|cell| {
                            //     cell::is_flagged(cell) || is_marked(cell)
                            // }) {
                            //     break 'ascent;
                            // }
                            match heap[i..][..arity].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    if j == 0 {
                                        mark(&mut heap[curr]);
                                    }
                                    let k = i + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => break 'ascent,
                            }
                            // continue 'ascent
                        }
                        cell::Str => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            cell::flag(&mut heap[i]);
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            match heap[i + 1..][..arity].iter().position(
                                |cell| {
                                    !cell::is_flagged(cell) && !is_marked(cell)
                                },
                            ) {
                                Some(j) => {
                                    let k = i + 1 + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => {
                                    // cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    // mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    break 'ascent;
                                }
                            }
                            // continue 'ascent
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    mark(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    let Some(p) = prev else { unreachable!() };
                    let cell = heap[p];
                    match cell.tag() {
                        cell::Ref => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            // Copy
                            {
                                let mut i = curr;
                                let cell = loop {
                                    let cell = heap[i];
                                    i = match cell.tag() {
                                        cell::Ref => {
                                            let a = unsafe {
                                                addr::from_raw(cell.value())
                                            };
                                            let j = a.value() as usize;
                                            if i == j {
                                                break match refs.get(&cell) {
                                                    Some(&cell) => cell,
                                                    None => {
                                                        let h = heap.len();
                                                        let a = addr::heap(h);
                                                        let cell =
                                                            cell::from_ref(a);
                                                        // refs.insert(cell0, cell);
                                                        cell
                                                    }
                                                };
                                            }
                                            j
                                        }
                                        cell::Con => break cell,
                                        cell::Lis | cell::Str => {
                                            break refs[&cell];
                                        }
                                    };
                                };
                                let cell1 = heap[curr];
                                // log::debug!("copy_term/2: ref {:?} {:?}", unsafe { addr::from_raw(heap[curr].value()) }, unsafe { addr::from_raw(cell.value()) });
                                refs.insert(cell1, cell);
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Con => unreachable!(),
                        cell::Lis => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            if is_marked(&heap[p]) {
                                unmark(&mut heap[p]);
                                curr += 1;
                                if true
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    let k = curr;
                                    curr = p;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                            }
                            curr -= 1;
                            // Copy
                            {
                                log::debug!("copy_term/2: Lis");
                                let i = curr;
                                let arity = 2;
                                let h = heap.len();
                                cell0 = cell::from_lis(h);
                                refs.insert(cell::from_lis(i), cell0);
                                for j in 0..arity {
                                    let cell0 = heap[i + j];
                                    match cell0.tag() {
                                        cell::Ref => match refs.get(&cell0) {
                                            Some(&cell) => {
                                                heap.push(cell);
                                            }
                                            None => {
                                                let h = heap.len();
                                                let a = addr::heap(h);
                                                let cell = cell::from_ref(a);
                                                refs.insert(cell0, cell);
                                                heap.push(cell);
                                            }
                                        },
                                        cell::Con => heap.push(cell0),
                                        cell::Lis | cell::Str => {
                                            // heap.push(refs[&cell0]);
                                            match refs.get(&cell0) {
                                                Some(&cell) => heap.push(cell),
                                                None => heap.push(cell0),
                                            }
                                        }
                                    }
                                }
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Str => {
                            let (i, arity) = heap[..curr]
                                .iter()
                                .enumerate()
                                .rev()
                                .find_map(|(i, &cell)| match cell.tag() {
                                    cell::Con => {
                                        let arity = adicity(cell);
                                        if arity > 0 {
                                            Some((i, arity))
                                        } else {
                                            None
                                        }
                                    }
                                    _ => None,
                                })
                                .unwrap();
                            let s = curr - (i + 1) + 1;
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            curr = p;
                            match heap[i + 1..][..arity]
                                .iter()
                                .skip(s)
                                .position(|cell| {
                                    true // str
                                        && !cell::is_flagged(cell)
                                        && !is_marked(cell)
                                }) {
                                Some(j) => {
                                    let k = i + 1 + s + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                                None => {
                                    // cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    // mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    // Copy
                                    log::debug!("copy_term/2: Str");
                                    let h = heap.len();
                                    cell0 = cell::from_str(h + 1);
                                    // refs.insert(cell::from_str(i), cell0);
                                    // refs.insert(heap[i - 1], cell0);
                                    heap.extend_from_slice(&[cell0, heap[i]]);
                                    for j in 0..arity {
                                        let cell0 = heap[i + 1 + j];
                                        match cell0.tag() {
                                            cell::Ref => {
                                                match refs.get(&cell0) {
                                                    Some(&cell) => {
                                                        heap.push(cell);
                                                    }
                                                    None => {
                                                        let h = heap.len();
                                                        let a = addr::heap(h);
                                                        let cell =
                                                            cell::from_ref(a);
                                                        refs.insert(
                                                            cell0, cell,
                                                        );
                                                        heap.push(cell);
                                                    }
                                                }
                                            }
                                            cell::Con => heap.push(cell0),
                                            cell::Lis | cell::Str => {
                                                // heap.push(refs[&cell0]);
                                                match refs.get(&cell0) {
                                                    Some(&cell) => {
                                                        heap.push(cell)
                                                    }
                                                    None => heap.push(cell0),
                                                }
                                            }
                                        }
                                    }
                                    // Descent
                                    next = Some(i);
                                    curr = p;
                                    prev = cell::hget(&heap[curr]); /* leap of faith */
                                    // if hold != next {
                                    //     prev = hold;
                                    // } else {
                                    //     prev = None;
                                    // }
                                }
                            }
                            // continue 'descent
                        }
                    }
                }
            }
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            heap.remove(h); // heap.truncate(h);
            heap.push(cell0);
            heap.iter_mut().for_each(|cell| match cell.tag() {
                cell::Ref => {
                    let a = unsafe { addr::from_raw(cell.value()) };
                    debug_assert_eq!(a.tag(), addr::Heap);
                    let i = a.value() as usize;
                    if i >= h {
                        *cell = cell::from_ref(addr::heap(i - 1));
                    }
                }
                cell::Con => (),
                cell::Lis => {
                    let i = cell.value() as usize;
                    if i >= h {
                        *cell = cell::from_lis(i - 1);
                    }
                }
                cell::Str => {
                    let i = cell.value() as usize;
                    if i >= h {
                        *cell = cell::from_str(i - 1);
                    }
                }
            });
            cell0 = heap.pop().unwrap();
            debug_assert!(!refs.keys().any(cell::is_flagged));
            debug_assert!(!refs.values().any(cell::is_flagged));
            // log::debug!("copy_term/2: len {:?} {:?}", crate::debug::P(&*self, cell0), crate::debug::P(&*self, &self.heap[h..]));
            // log::debug!("copy_term/2: flags {:?}", self.heap[h..].iter().map(cell::is_flagged).collect::<Vec<_>>());
            debug_assert!(!heap[h..].iter().any(cell::is_flagged));
            debug_assert!(!heap.iter().any(cell::is_flagged));
            debug_assert_eq!(self.heap.len(), self.h + size);
            self.h = self.heap.len();
        }
        debug_assert!(
            !self
                .heap
                .iter()
                .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell))
        );
        // assert!(
        //     self.heap == heap,
        //     "{} {} {}",
        //     heap.len(),
        //     self.h,
        //     self.heap.len()
        // );
        log::debug!(
            "copy_term/2: len {:?} {:?}",
            crate::debug::P(&*self, cell0),
            crate::debug::P(&*self, &self.heap[h..])
        );
        log::debug!(
            "copy_term/2: flags {:?}",
            self.heap[h..].iter().map(cell::is_flagged).collect::<Vec<_>>()
        );
        cell0
    }

    //fn term_copy_rec(
    //    &mut self,
    //    refs: &mut HashMap<Cell, Cell>,
    //    deep: bool,
    //    a0: Addr,
    //) -> Cell {
    //    let cell0 = *self.store(a0);
    //    if !deep && self.is_ground(a0) {
    //        return cell0;
    //    }
    //    match cell0.tag() {
    //        cell::Ref => *refs.entry(cell0).or_insert(cell),
    //        cell::Con => cell0,
    //        cell::Lis => {
    //            let i = cell0.value() as usize;
    //            let arity = 2;
    //            for j in 0..arity {
    //            }
    //        }
    //        cell::Str => {
    //            let i = cell0.value() as usize;
    //            let arity = 2;
    //            for j in 0..arity {
    //            }
    //        }
    //    }
    //}
    //// Cell
    //pub fn term_copy(&mut self, deep: bool, a0: Addr) -> Cell {
    //    let ss = |start, size| start..start + size;
    //    let mut stack = Vec::new();
    //    let mut refs = HashMap::new();
    //}

    // Cell
    pub fn term_copy(&mut self, deep: bool, a0: Addr) -> Cell {
        let a = self.deref(a0);
        let mut cell = {
            let cell = *self.store(a);
            match cell.tag() {
                cell::Ref => {
                    let h = self.h;
                    let cell = cell::from_ref(addr::heap(h));
                    self.heap.push(cell);
                    self.h += 1;
                    return cell;
                }
                cell::Con => return cell,
                cell::Lis | cell::Str => {
                    if !deep && self.is_ground(a) {
                        return cell;
                    }
                    cell::from_ref(a)
                }
            }
        };
        let ss = |start, size| start..start + size;
        let mut stack = Vec::new();
        let mut refs = HashMap::new();
        let mut pdl = vec![a];
        let h = self.h;
        loop {
            match stack.last_mut() {
                Some((arity, _)) => {
                    if *arity == 0 {
                        let h = self.h;
                        let (_, a) = stack.pop().unwrap();
                        let _cell = *self.store(a);
                        let (arity, addrs) = match _cell.tag() {
                            cell::Ref | cell::Con => unreachable!(),
                            cell::Lis => {
                                let i = _cell.value() as usize;
                                let arity = 2;
                                cell = cell::from_lis(h);
                                refs.insert(a, cell);
                                (arity, ss(i, arity).map(addr::heap))
                            }
                            cell::Str => {
                                let i = _cell.value() as usize;
                                let pi = {
                                    let _cell = self.heap[i];
                                    debug_assert_eq!(_cell.tag(), cell::Con);
                                    let c =
                                        unsafe { con::from_raw(_cell.value()) };
                                    debug_assert_eq!(c.tag(), con::Atom);
                                    unsafe { con::pi::from_raw(c.value()) }
                                };
                                let arity = *pi.arity() as usize;
                                cell = cell::from_str(h + 1);
                                refs.insert(a, cell);
                                self.heap.extend_from_slice(&[
                                    cell,
                                    cell::from_pi(pi),
                                ]);
                                self.h += 2;
                                (arity, ss(i + 1, arity).map(addr::heap))
                            }
                        };
                        debug_assert!(self.h + arity < cell::addr::MAX);
                        for a in addrs {
                            let a = self.deref(a);
                            let _cell = *self.store(a);
                            let cell = match _cell.tag() {
                                cell::Ref => {
                                    let h = self.h;
                                    *refs.entry(a).or_insert_with(|| {
                                        cell::from_ref(addr::heap(h))
                                    })
                                }
                                cell::Con => _cell,
                                cell::Lis | cell::Str => refs[&a],
                            };
                            self.heap.push(cell);
                            self.h += 1;
                        }
                        continue;
                    }
                    *arity -= 1
                }
                None => (),
            }
            let a = match pdl.pop() {
                Some(a) => self.deref(a),
                None => break,
            };
            let _cell = *self.store(a);
            match _cell.tag() {
                cell::Ref | cell::Con => (),
                cell::Lis => {
                    let i = _cell.value() as usize;
                    let mut skip = false;
                    refs.entry(a)
                        .and_modify(|_| skip = true)
                        .or_insert_with(|| cell::from_ref(a));
                    if skip || (!deep && self.is_ground(a)) {
                        continue;
                    }
                    let arity = 2;
                    stack.push((arity, a));
                    pdl.extend(ss(i, arity).map(addr::heap).rev());
                }
                cell::Str => {
                    let i = _cell.value() as usize;
                    let mut skip = false;
                    refs.entry(a)
                        .and_modify(|_| skip = true)
                        .or_insert_with(|| cell::from_ref(a));
                    if skip || (!deep && self.is_ground(a)) {
                        continue;
                    }
                    let pi = {
                        let _cell = self.heap[i];
                        debug_assert_eq!(_cell.tag(), cell::Con);
                        let c = unsafe { con::from_raw(_cell.value()) };
                        debug_assert_eq!(c.tag(), con::Atom);
                        unsafe { con::pi::from_raw(c.value()) }
                    };
                    let arity = *pi.arity() as usize;
                    stack.push((arity, a));
                    pdl.extend(ss(i + 1, arity).map(addr::heap).rev());
                }
            }
        }
        self.heap[h..].iter_mut().for_each(|cell| match cell.tag() {
            cell::Ref => {
                let a = unsafe { addr::from_raw(cell.value()) };
                match refs.get(&a).copied() {
                    Some(cell0) => *cell = cell0,
                    None => (),
                }
            }
            _ => (),
        });
        // {
        //     use crate::debug::P;

        //     log::debug!(
        //         "copy: {} {} {:?} {:?}",
        //         h,
        //         self.heap[h..].len(),
        //         P(&*self, &self.heap[h..]),
        //         P(&*self, cell)
        //     );
        // }
        cell
    }

    // Cell
    pub fn term_copy2(&mut self, a0: Addr) -> Cell {
        assert_eq!(self.h, self.heap.len());
        {
            let a = self.deref(a0);
            let cell = *self.store(a);
            match cell.tag() {
                cell::Ref => {
                    let h = self.h;
                    let a = addr::heap(h);
                    let cell = cell::from_ref(a);
                    self.heap.push(cell);
                    self.h += 1;
                    return cell;
                }
                cell::Con => return cell,
                cell::Lis | cell::Str => (),
            }
        }
        fn deref(heap: &[Cell], mut i: usize) -> (usize, Cell) {
            loop {
                let cell = unsafe { *heap.get_unchecked(i) };
                i = match cell.tag() {
                    cell::Ref => {
                        let a = unsafe { addr::from_raw(cell.value()) };
                        debug_assert_eq!(a.tag(), addr::Heap);
                        let j = a.value() as usize;
                        if i == j {
                            break (i, cell);
                        }
                        j
                    }
                    cell::Con | cell::Lis | cell::Str => break (i, cell),
                }
            }
        }
        // use crate::debug::P;
        #[cfg(debug_assertions)]
        let clone = self.heap.clone();
        let h = self.h;
        self.heap.push(*self.store(self.deref(a0)));
        let (mut dst, mut src) = (h + 1, h);
        // log::debug!("copy: {}", h);
        // log::debug!("copy: {} {} {:?}", src, dst, P(&*self, &self.heap[h..]));
        // let mut cell = self.heap[src];
        let (mut i, mut cell) = deref(&self.heap, src);
        // let mut a = self.deref(addr::heap(src));
        // let mut cell = *self.store(a);
        'copy: loop {
            // let mut a0 = self.deref(addr::heap(src));
            // let mut cell = *self.store(a0);
            // log::debug!(
            //     "copy: deref-store {:?} {:?} {:?}",
            //     a0,
            //     P(&*self, cell),
            //     cell::is_flagged(&cell)
            // );
            // log::debug!(
            //     "copy: loop {} {} {:?}",
            //     src,
            //     dst,
            //     P(&*self, &self.heap[src..])
            // );
            // while cell::is_flagged(&cell) {
            //     match cell.tag() {
            //         cell::Ref | cell::Con | cell::Str => unreachable!(),
            //         cell::Lis => {
            //             let i = cell.value() as usize;
            //             let a = self.deref(addr::heap(i));
            //             if a0 == a {
            //                 let cell = cell::from_ref(addr::heap(src));
            //                 self.heap[i] = cell;
            //                 self.heap[src] = cell;
            //                 src += 1;
            //                 continue 'copy;
            //             }
            //             a0 = a;
            //             cell = *self.store(a0);
            //         }
            //     }
            // }
            match cell.tag() {
                // cell::Ref => 'reference: {
                //     let mut a0 = unsafe { addr::from_raw(cell.value()) };
                //     a0 = self.deref(a0);
                //     cell = *self.store(a0);
                //     while cell::is_flagged(&cell) {
                //         match cell.tag() {
                //             cell::Ref | cell::Con | cell::Str => unreachable!(),
                //             cell::Lis => {
                //                 let i = cell.value() as usize;
                //                 let a = self.deref(addr::heap(i));
                //                 if a0 == a {
                //                     let cell = cell::from_ref(addr::heap(src));
                //                     self.heap[i] = cell;
                //                     self.heap[src] = cell;
                //                     break 'reference;
                //                 }
                //                 a0 = a;
                //                 cell = *self.store(a0);
                //             }
                //         }
                //     }
                //     let cell::Ref = cell.tag() else { continue 'copy };
                //     // if let cell::Ref = cell.tag() {
                //         let i = a0.value() as usize;
                //         let cell = self.heap[i];
                //         debug_assert!(!cell::is_flagged(&cell));
                //         if i < h {
                //             self.trail.extend_from_slice(&[
                //                 cell::from_ref(addr::heap(i)),
                //                 cell,
                //             ]);
                //             let i = a0.value() as usize;
                //             let cell = cell::from_ref(addr::heap(src));
                //             self.heap[i] = cell;
                //             self.heap[src] = cell;
                //         } else {
                //             self.heap[src] = cell;
                //         }
                //     // } else {
                //     //     continue 'copy
                //     // }
                // }
                cell::Ref => {
                    let a = unsafe { addr::from_raw(cell.value()) };
                    debug_assert_eq!(a.tag(), addr::Heap);
                    let i = a.value() as usize;
                    let cell = self.heap[i];
                    debug_assert!(!cell::is_flagged(&cell));
                    if i < h {
                        self.trail.extend_from_slice(&[
                            cell::from_ref(addr::heap(i)),
                            cell,
                        ]);
                        let i = a.value() as usize;
                        let cell = cell::from_ref(addr::heap(src));
                        self.heap[i] = cell;
                        self.heap[src] = cell;
                    } else {
                        self.heap[src] = cell;
                    }
                }
                cell::Con => (),
                cell::Lis => 'lis: {
                    // core::hint::cold_path(); // better but at what price?
                    // let mut a0 = a;
                    while cell::is_flagged(&cell) {
                        // core::hint::cold_path(); // no effect?
                        match cell.tag() {
                            cell::Ref | cell::Con | cell::Str => unreachable!(),
                            cell::Lis => {
                                let (i0, cell0) =
                                    deref(&self.heap, cell.value() as _);
                                if i == i0 {
                                    let cell = cell::from_ref(addr::heap(src));
                                    self.heap[i] = cell;
                                    self.heap[src] = cell;
                                    break 'lis;
                                }
                                i = i0;
                                cell = cell0;
                            } // cell::Lis => {
                              //     let i = cell.value() as usize;
                              //     let a = self.deref(addr::heap(i));
                              //     if a0 == a {
                              //         let cell = cell::from_ref(addr::heap(src));
                              //         self.heap[i] = cell;
                              //         self.heap[src] = cell;
                              //         break 'lis;
                              //     }
                              //     a0 = a;
                              //     cell = *self.store(a0);
                              // }
                        }
                    }
                    // log::debug!("copy: lis {:?} {:?}", a0, P(&*self, cell));
                    let cell::Lis = cell.tag() else { continue 'copy };
                    let i = cell.value() as usize;
                    if cell::is_flagged(&self.heap[i]) {
                        let mut cell = self.heap[i];
                        cell::unflag(&mut cell);
                        self.heap[src] = cell;
                    } else {
                        if i < h {
                            let cell = self.heap[i];
                            self.trail.extend_from_slice(&[
                                cell::from_ref(addr::heap(i)),
                                cell,
                            ]);
                            let arity = 2;
                            let cell = cell::from_lis(dst);
                            self.heap.extend_from_within(i..i + arity);
                            self.heap[i] = cell;
                            cell::flag(&mut self.heap[i]);
                            self.heap[src] = cell;
                            dst += arity;
                        } else {
                            self.heap[src] = cell;
                        }
                    }
                }
                cell::Str => {
                    let i = cell.value() as usize;
                    if cell::is_flagged(&self.heap[i]) {
                        let mut cell = self.heap[i];
                        cell::unflag(&mut cell);
                        self.heap[src] = cell;
                    } else {
                        if i < h {
                            let cell = self.heap[i];
                            self.trail.extend_from_slice(&[
                                cell::from_ref(addr::heap(i)),
                                cell,
                            ]);
                            // debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            let cell = cell::from_str(dst);
                            self.heap.extend_from_within(i..i + 1 + arity);
                            self.heap[i] = cell;
                            cell::flag(&mut self.heap[i]);
                            self.heap[src] = cell;
                            dst += 1 + arity;
                        } else {
                            self.heap[src] = cell;
                        }
                    }
                }
            }
            // log::debug!(
            //     "copy: next {} {} {:?}",
            //     src,
            //     dst,
            //     P(&*self, &self.heap[src..])
            // );
            src += 1;
            if src >= dst {
                break;
            }
            // cell = self.heap[src];
            (i, cell) = deref(&self.heap, src);
            // a = self.deref(addr::heap(src));
            // cell = *self.store(a);
        }
        // log::debug!("copy: {} {}  {:?}", src, dst, P(&*self, &self.heap[h..]));
        // self.trail.drain(self.tr..).rev();
        while self.tr < self.trail.len() {
            let cell = unsafe { self.trail.pop().unwrap_unchecked() };
            let a = unsafe {
                let cell = self.trail.pop().unwrap_unchecked();
                debug_assert_eq!(cell.tag(), cell::Ref);
                addr::from_raw(cell.value())
            };
            debug_assert_eq!(a.tag(), addr::Heap);
            let i = a.value() as usize;
            self.heap[i] = cell;
        }
        debug_assert!(
            !self
                .heap
                .iter()
                .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell))
        );
        #[cfg(debug_assertions)]
        debug_assert_eq!(&self.heap[..h], clone);
        self.h = self.heap.len();
        self.heap[h]
    }

    // Cell
    pub fn term_copy3(&mut self, a0: Addr) -> Cell {
        // This implementation has the issue that marking cyclic is hard.
        assert_eq!(self.h, self.heap.len());
        {
            let a = self.deref(a0);
            let cell = *self.store(a);
            match cell.tag() {
                cell::Ref => {
                    let h = self.h;
                    let a = addr::heap(h);
                    let cell = cell::from_ref(a);
                    self.heap.push(cell);
                    self.h += 1;
                    return cell;
                }
                cell::Con => return cell,
                cell::Lis | cell::Str => (),
            }
        }
        use crate::debug::P;
        {
            let cell = *self.store(self.deref(a0));
            log::debug!("copy: {} {:?}", self.h, P(&*self, cell));
        }
        debug_assert!(!self.heap.iter().any(cell::is_flagged));
        fn deref(heap: &[Cell], mut i: usize) -> (usize, Cell) {
            loop {
                let cell = unsafe { *heap.get_unchecked(i) };
                i = match cell.tag() {
                    cell::Ref => {
                        let a = unsafe { addr::from_raw(cell.value()) };
                        debug_assert_eq!(a.tag(), addr::Heap);
                        let j = a.value() as usize;
                        if i == j {
                            break (i, cell);
                        }
                        j
                    }
                    cell::Con | cell::Lis | cell::Str => break (i, cell),
                }
            }
        }
        #[cfg(debug_assertions)]
        let clone = self.heap.clone();
        let h = self.h;
        // Functor arity.
        fn adicity(cell: Cell) -> usize {
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            match c.tag() {
                con::Flt | con::Int => 0,
                con::Atom => {
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    *pi.arity() as usize
                }
            }
        }
        // post-order coloring from left to right
        let mut cell0 = *self.store(self.deref(a0));
        let root = self.heap.len();
        self.heap.push(cell0);
        {
            // debug_assert!(!self.heap.iter().any(cell::is_flagged));
            fn mark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                cell::is_marked(cell)
            }
            // Initial Phase.
            // let cell0 = *self.store(self.deref(a0));
            let heap = &mut self.heap;
            // let root = heap.len();
            // heap.push(cell0);
            // unmark(&mut heap[root]);
            let (mut prev, mut curr, mut next) =
                (None, root, cell::hget(&heap[root]));
            // Marking Phase.
            'outer: loop {
                // Ascent
                'ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    log::debug!(
                        "copy ascent: {:?} {:?} {:?}  {:?} {:?}",
                        prev,
                        curr,
                        next,
                        heap[curr],
                        is_marked(&heap[curr])
                    );
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            if curr == i {
                                break 'ascent;
                            }
                            let hold = cell::hput(&mut heap[i], curr);
                            prev = Some(curr);
                            curr = i;
                            next = hold;
                            // continue 'ascent
                        }
                        cell::Con => break 'ascent,
                        cell::Lis => {
                            let i = next.unwrap();
                            let arity = 2;
                            // if heap[i..][..len].iter().all(|cell| {
                            //     cell::is_flagged(cell) || is_marked(cell)
                            // }) {
                            //     break 'ascent;
                            // }
                            match heap[i..][..arity].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    if j == 0 {
                                        mark(&mut heap[curr]);
                                    }
                                    let k = i + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => {
                                    // for j in 0..arity {
                                    //     let (_, cell) = deref(heap, i + j);
                                    //     if is_marked(&cell) {
                                    //         mark(&mut heap[curr]);
                                    //         break;
                                    //     }
                                    // }
                                    break 'ascent;
                                }
                            }
                            // continue 'ascent
                        }
                        cell::Str => {
                            let i = next.unwrap();
                            // if cell::is_flagged(&heap[i]) {
                            //     break 'ascent;
                            // }
                            if is_marked(&heap[i]) {
                                mark(&mut heap[curr]);
                                break 'ascent;
                            }
                            cell::flag(&mut heap[i]);
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            match heap[i + 1..][..arity].iter().position(
                                |cell| {
                                    !cell::is_flagged(cell) && !is_marked(cell)
                                },
                            ) {
                                Some(j) => {
                                    let k = i + 1 + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => {
                                    cell::unflag(&mut heap[i]);
                                    for j in 0..arity {
                                        let (_, cell) = deref(heap, i + 1 + j);
                                        if is_marked(&cell) {
                                            mark(&mut heap[curr]);
                                            mark(&mut heap[i]);
                                            break;
                                        }
                                    }
                                    break 'ascent;
                                }
                            }
                            // continue 'ascent
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    if let Some(i) = next {
                        cell::hput(&mut heap[curr], i);
                    }
                    {
                        let cell = heap[curr];
                        match cell.tag() {
                            cell::Ref => {
                                let a = unsafe { addr::from_raw(cell.value()) };
                                debug_assert_eq!(a.tag(), addr::Heap);
                                let i = a.value() as usize;
                                if curr == i || is_marked(&heap[i]) {
                                    mark(&mut heap[curr]);
                                }
                            }
                            cell::Con => (),
                            cell::Lis => {
                                let arity = 2;
                                let i = cell.value() as usize;
                                if heap[i..][..arity].iter().any(is_marked) {
                                    mark(&mut heap[curr]);
                                }
                                // let i = curr;
                                // for j in 0..arity {
                                //     let (_, cell) = deref(heap, i + j);
                                //     if is_marked(&cell) {
                                //         mark(&mut heap[curr]);
                                //         break;
                                //     }
                                // }
                            }
                            cell::Str => {
                                let i = cell.value() as usize;
                                let cell = heap[i];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = unsafe { con::from_raw(cell.value()) };
                                debug_assert_eq!(c.tag(), con::Atom);
                                let pi =
                                    unsafe { con::pi::from_raw(c.value()) };
                                if is_marked(&heap[i]) {
                                    mark(&mut heap[curr]);
                                }
                                let arity = *pi.arity() as usize;
                                if heap[i + 1..][..arity].iter().any(is_marked)
                                {
                                    mark(&mut heap[curr]);
                                    mark(&mut heap[i]);
                                }
                                // for j in 0..arity {
                                //     let (_, cell) = deref(heap, i + 1 + j);
                                //     if is_marked(&cell) {
                                //         mark(&mut heap[curr]);
                                //         mark(&mut heap[i]);
                                //         break;
                                //     }
                                // }
                            }
                        }
                    }
                    log::debug!(
                        "copy descent: {:?} {:?} {:?}  {:?} {:?}",
                        prev,
                        curr,
                        next,
                        heap[curr],
                        is_marked(&heap[curr])
                    );
                    // mark(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    let Some(p) = prev else { unreachable!() };
                    let cell = heap[p];
                    match cell.tag() {
                        cell::Ref => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Con => unreachable!(),
                        cell::Lis => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            if is_marked(&heap[p]) {
                                unmark(&mut heap[p]);
                                curr += 1;
                                if true // lis
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    let k = curr;
                                    curr = p;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                            }
                            curr -= 1;
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Str => {
                            let (i, arity) = heap[..curr]
                                .iter()
                                .enumerate()
                                .rev()
                                .find_map(|(i, &cell)| match cell.tag() {
                                    cell::Con => {
                                        let arity = adicity(cell);
                                        if arity > 0 {
                                            Some((i, arity))
                                        } else {
                                            None
                                        }
                                    }
                                    _ => None,
                                })
                                .unwrap();
                            let s = curr - (i + 1) + 1;
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            curr = p;
                            match heap[i + 1..][..arity]
                                .iter()
                                .skip(s)
                                .position(|cell| {
                                    true // str
                                        && !cell::is_flagged(cell)
                                        && !is_marked(cell)
                                }) {
                                Some(j) => {
                                    let k = i + 1 + s + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                                None => {
                                    cell::unflag(&mut heap[i]);
                                    for j in 0..arity {
                                        let (_, cell) = deref(heap, i + 1 + j);
                                        if is_marked(&cell) {
                                            mark(&mut heap[p]);
                                            mark(&mut heap[i]);
                                            break;
                                        }
                                    }
                                    // Descent
                                    next = Some(i);
                                    curr = p;
                                    prev = cell::hget(&heap[curr]); /* leap of faith */
                                    // if hold != next {
                                    //     prev = hold;
                                    // } else {
                                    //     prev = None;
                                    // }
                                }
                            }
                            // continue 'descent
                        }
                    }
                }
            }
            debug_assert_eq!(heap[root].tag(), cell0.tag());
            debug_assert_eq!(heap[root].value(), cell0.value());
            debug_assert!(!heap.iter().any(cell::is_flagged));
            // heap.truncate(root);
        }
        let cell = unsafe { self.heap.pop().unwrap_unchecked() };
        if !cell::is_marked(&cell) {
            return cell0;
        }
        {
            let heap: Vec<_> = self
                .heap
                .iter()
                .enumerate()
                .map(|(i, cell)| (cell::is_marked(cell), i, P(&*self, *cell)))
                .collect();
            log::debug!("heap0: {:?}", heap);
        }
        cell::mark(&mut cell0);
        let cell = {
            log::debug!("copy: h {}", h);
            self.heap.push(cell0);
            let (mut dst, mut src) = (h + 1, h);
            // log::debug!("copy: {}", h);
            // log::debug!("copy: {} {} {:?}", src, dst, P(&*self, &self.heap[h..]));
            'copy: while src < dst {
                let (mut i, mut cell) = deref(&self.heap, src);
                // let j = i;
                // log::debug!(
                //     "copy: deref-store {:?} {:?} {:?}",
                //     a0,
                //     P(&*self, cell),
                //     cell::is_flagged(&cell)
                // );
                log::debug!(
                    "copy: loop {} {} {:?}  {} {:?} {:?}",
                    src,
                    dst,
                    P(&*self, &self.heap[src..]),
                    i,
                    P(&*self, cell),
                    cell::is_marked(&cell),
                );
                match cell.tag() {
                    cell::Ref | cell::Con | cell::Lis => {
                        if !cell::is_marked(&self.heap[i]) && i < h {
                            src += 1;
                            continue 'copy;
                        }
                    }
                    cell::Str => {
                        let i = cell.value() as usize;
                        log::debug!(
                            "copy: str {} {:?}",
                            i,
                            P(&*self, self.heap[i])
                        );
                        if !cell::is_marked(&self.heap[i])
                            && !cell::is_flagged(&self.heap[i])
                            && i < h
                        {
                            src += 1;
                            continue 'copy;
                        }
                    }
                }
                if cell::is_flagged(&cell) {
                    while cell::is_flagged(&cell) {
                        match cell.tag() {
                            cell::Ref | cell::Con | cell::Str => unreachable!(),
                            cell::Lis => {
                                let (i0, cell0) =
                                    deref(&self.heap, cell.value() as _);
                                if i == i0 {
                                    let cell = cell::from_ref(addr::heap(src));
                                    self.heap[i] = cell;
                                    self.heap[src] = cell;
                                    src += 1;
                                    continue 'copy;
                                }
                                i = i0;
                                cell = cell0;
                            }
                        }
                    }
                }
                match cell.tag() {
                    cell::Ref => {
                        let a = unsafe { addr::from_raw(cell.value()) };
                        debug_assert_eq!(a.tag(), addr::Heap);
                        let i = a.value() as usize;
                        let cell = self.heap[i];
                        debug_assert!(!cell::is_flagged(&cell));
                        if i < h
                        /* && cell::is_marked(&self.heap[j]) */
                        {
                            self.trail.extend_from_slice(&[
                                cell::from_ref(addr::heap(i)),
                                cell,
                            ]);
                            let i = a.value() as usize;
                            let cell = cell::from_ref(addr::heap(src));
                            self.heap[i] = cell;
                            self.heap[src] = cell;
                        } else {
                            self.heap[src] = cell;
                        }
                    }
                    cell::Con => cell::unmark(&mut self.heap[src]),
                    cell::Lis => {
                        // while cell::is_flagged(&cell) {
                        //     match cell.tag() {
                        //         cell::Ref | cell::Con | cell::Str => unreachable!(),
                        //         cell::Lis => {
                        //             let i = cell.value() as usize;
                        //             let a = self.deref(addr::heap(i));
                        //             if a0 == a {
                        //                 let cell = cell::from_ref(addr::heap(src));
                        //                 self.heap[i] = cell;
                        //                 self.heap[src] = cell;
                        //                 break 'inner;
                        //                 // src += 1;
                        //                 // continue 'copy;
                        //             }
                        //             a0 = a;
                        //             cell = *self.store(a0);
                        //         }
                        //     }
                        // }
                        // log::debug!("copy: lis {:?} {:?}", a0, P(&*self, cell));
                        let i = cell.value() as usize;
                        log::debug!(
                            "copy: lis {} {:?} {:?}",
                            i,
                            P(&*self, self.heap[i]),
                            cell::is_flagged(&self.heap[i])
                        );
                        if cell::is_flagged(&self.heap[i]) {
                            let mut cell = self.heap[i];
                            cell::unflag(&mut cell);
                            self.heap[src] = cell;
                        } else {
                            if i < h
                            /* && cell::is_marked(&self.heap[j]) */
                            {
                                let cell = self.heap[i];
                                self.trail.extend_from_slice(&[
                                    cell::from_ref(addr::heap(i)),
                                    cell,
                                ]);
                                let arity = 2;
                                let cell = cell::from_lis(dst);
                                self.heap.extend_from_within(i..i + arity);
                                self.heap[i] = cell;
                                cell::flag(&mut self.heap[i]);
                                self.heap[src] = cell;
                                dst += arity;
                            } else {
                                self.heap[src] = cell;
                            }
                        }
                    }
                    cell::Str => {
                        let i = cell.value() as usize;
                        if cell::is_flagged(&self.heap[i]) {
                            let mut cell = self.heap[i];
                            cell::unflag(&mut cell);
                            self.heap[src] = cell;
                        } else {
                            if i < h
                            /* && cell::is_marked(&self.heap[j]) */
                            {
                                let cell = self.heap[i];
                                self.trail.extend_from_slice(&[
                                    cell::from_ref(addr::heap(i)),
                                    cell,
                                ]);
                                // debug_assert_eq!(cell.tag(), cell::Con);
                                let c = unsafe { con::from_raw(cell.value()) };
                                debug_assert_eq!(c.tag(), con::Atom);
                                let pi =
                                    unsafe { con::pi::from_raw(c.value()) };
                                let arity = *pi.arity() as usize;
                                let cell = cell::from_str(dst);
                                self.heap.extend_from_within(i..i + 1 + arity);
                                self.heap[i] = cell;
                                cell::flag(&mut self.heap[i]);
                                self.heap[src] = cell;
                                dst += 1 + arity;
                            } else {
                                self.heap[src] = cell;
                            }
                        }
                    }
                }
                log::debug!(
                    "copy: next {} {} {:?}",
                    src,
                    dst,
                    P(&*self, &self.heap[src..])
                );
                src += 1;
            }
            // log::debug!("copy: {} {}  {:?}", src, dst, P(&*self, &self.heap[h..]));
            // self.trail.drain(self.tr..).rev();
            while self.tr < self.trail.len() {
                let cell = unsafe { self.trail.pop().unwrap_unchecked() };
                let a = unsafe {
                    let cell = self.trail.pop().unwrap_unchecked();
                    debug_assert_eq!(cell.tag(), cell::Ref);
                    addr::from_raw(cell.value())
                };
                debug_assert_eq!(a.tag(), addr::Heap);
                let i = a.value() as usize;
                self.heap[i] = cell;
            }
            {
                let heap: Vec<_> = self.heap[h..]
                    .iter()
                    .map(|cell| (cell::is_marked(cell), P(&*self, *cell)))
                    .collect();
                log::debug!("copy: {:?}", heap);
            }
            log::debug!("copy: {} {:?}", h, P(&*self, &self.heap[h..]));
            debug_assert!(
                !self
                    .heap[h..]
                    .iter()
                    .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell))
            );
            self.h = self.heap.len();
            self.heap[h]
        };
        log::debug!("copy: unmarking");
        let root = self.heap.len();
        self.heap.push(cell0);
        // {
        //     let heap: Vec<_> = self
        //         .heap
        //         .iter()
        //         .map(|cell| (cell::is_marked(cell), P(&*self, *cell)))
        //         .collect();
        //     log::debug!("heap0: {:?}", heap);
        // }
        // {
        //     let mut clone0 = self.heap.clone();
        //     clone0.iter_mut().for_each(cell::unmark);
        //     debug_assert_eq!(clone0, clone);
        // }
        {
            // debug_assert!(!self.heap.iter().any(cell::is_flagged));
            fn mark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                !cell::is_marked(cell)
            }
            // Initial Phase.
            // let cell0 = *self.store(self.deref(a0));
            let heap = &mut self.heap;
            // let root = heap.len();
            // heap.push(cell0);
            // unmark(&mut heap[root]);
            let (mut prev, mut curr, mut next) =
                (None, root, cell::hget(&heap[root]));
            // Marking Phase.
            'outer: loop {
                // Ascent
                'ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            if curr == i {
                                break 'ascent;
                            }
                            let hold = cell::hput(&mut heap[i], curr);
                            prev = Some(curr);
                            curr = i;
                            next = hold;
                            // continue 'ascent
                        }
                        cell::Con => break 'ascent,
                        cell::Lis => {
                            let i = next.unwrap();
                            let arity = 2;
                            // if heap[i..][..len].iter().all(|cell| {
                            //     cell::is_flagged(cell) || is_marked(cell)
                            // }) {
                            //     break 'ascent;
                            // }
                            match heap[i..][..arity].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    if j == 0 {
                                        mark(&mut heap[curr]);
                                    }
                                    let k = i + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => break 'ascent,
                            }
                            // continue 'ascent
                        }
                        cell::Str => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            cell::flag(&mut heap[i]);
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            match heap[i + 1..][..arity].iter().position(
                                |cell| {
                                    !cell::is_flagged(cell) && !is_marked(cell)
                                },
                            ) {
                                Some(j) => {
                                    let k = i + 1 + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => {
                                    cell::unflag(&mut heap[i]);
                                    mark(&mut heap[i]);
                                    break 'ascent;
                                }
                            }
                            // continue 'ascent
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    mark(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    let Some(p) = prev else { unreachable!() };
                    let cell = heap[p];
                    match cell.tag() {
                        cell::Ref => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Con => unreachable!(),
                        cell::Lis => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            if is_marked(&heap[p]) {
                                unmark(&mut heap[p]);
                                curr += 1;
                                if true // lis
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    let k = curr;
                                    curr = p;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                            }
                            curr -= 1;
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Str => {
                            let (i, arity) = heap[..curr]
                                .iter()
                                .enumerate()
                                .rev()
                                .find_map(|(i, &cell)| match cell.tag() {
                                    cell::Con => {
                                        let arity = adicity(cell);
                                        if arity > 0 {
                                            Some((i, arity))
                                        } else {
                                            None
                                        }
                                    }
                                    _ => None,
                                })
                                .unwrap();
                            let s = curr - (i + 1) + 1;
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            curr = p;
                            match heap[i + 1..][..arity]
                                .iter()
                                .skip(s)
                                .position(|cell| {
                                    true // str
                                        && !cell::is_flagged(cell)
                                        && !is_marked(cell)
                                }) {
                                Some(j) => {
                                    let k = i + 1 + s + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                                None => {
                                    cell::unflag(&mut heap[i]);
                                    mark(&mut heap[i]);
                                    // Descent
                                    next = Some(i);
                                    curr = p;
                                    prev = cell::hget(&heap[curr]); /* leap of faith */
                                    // if hold != next {
                                    //     prev = hold;
                                    // } else {
                                    //     prev = None;
                                    // }
                                }
                            }
                            // continue 'descent
                        }
                    }
                }
            }
            debug_assert_eq!(heap[root].tag(), cell0.tag());
            debug_assert_eq!(heap[root].value(), cell0.value());
            heap.truncate(root);
            debug_assert!(!heap.iter().any(cell::is_flagged));
        }
        // {
        //     let heap: Vec<_> = self
        //         .heap
        //         .iter()
        //         .map(|cell| (cell::is_marked(cell), P(&*self, *cell)))
        //         .collect();
        //     log::debug!("heap1: {:?}", heap);
        // }
        debug_assert!(
            !self
                .heap
                .iter()
                .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell))
        );
        #[cfg(debug_assertions)]
        debug_assert_eq!(&self.heap[..h], clone);
        cell
    }

    // Cell
    //pub fn term_copy(&mut self, a0: Addr) -> Cell {
    //    debug_assert_eq!(self.h, self.heap.len());
    //    {
    //        let a = self.deref(a0);
    //        let cell = *self.store(a);
    //        match cell.tag() {
    //            cell::Ref => {
    //                let h = self.h;
    //                let a = addr::heap(h);
    //                let cell = cell::from_ref(a);
    //                self.heap.push(cell);
    //                self.h += 1;
    //                return cell;
    //            }
    //            cell::Con => return cell,
    //            cell::Lis | cell::Str => {
    //                if self.is_ground(a) {
    //                    return cell;
    //                }
    //                self.term_twin(a0)
    //            }
    //        }
    //    }
    //}

    // Cell
    pub fn term_twin_naive(&mut self, a0: Addr) -> Cell {
        log::trace!("twin good");
        debug_assert_eq!(self.h, self.heap.len());
        {
            let a = self.deref(a0);
            let cell = *self.store(a);
            match cell.tag() {
                cell::Ref => {
                    let h = self.h;
                    let a = addr::heap(h);
                    let cell = cell::from_ref(a);
                    self.heap.push(cell);
                    self.h += 1;
                    return cell;
                }
                cell::Con => return cell,
                cell::Lis | cell::Str => (),
            }
        }
        let h = self.h;
        let mut refs = HashMap::new();
        let (mut src, mut dst) = (h, h);
        self.heap.push(*self.store(self.deref(a0)));
        dst += 1;
        while src < dst {
            let cell0 = *self.store(self.deref(addr::heap(src)));
            let cell = match cell0.tag() {
                cell::Ref => {
                    match refs.get(&cell0) {
                        Some(&cell) => cell,
                        None => {
                            // new
                            let cell = cell::from_ref(addr::heap(src));
                            refs.insert(cell0, cell);
                            dst += 0;
                            cell
                        }
                    }
                }
                cell::Con => cell0,
                cell::Lis => {
                    match refs.get(&cell0) {
                        Some(&cell) => cell,
                        None => {
                            let i = cell0.value() as usize;
                            let arity = 2;
                            self.heap.extend_from_within(i..i + arity);
                            // new
                            let cell = cell::from_lis(dst);
                            refs.insert(cell0, cell);
                            dst += arity;
                            cell
                        }
                    }
                }
                cell::Str => {
                    match refs.get(&cell0) {
                        Some(&cell) => cell,
                        None => {
                            let i = cell0.value() as usize;
                            let cell = self.heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            self.heap.extend_from_within(i..i + 1 + arity);
                            // new
                            let cell = cell::from_str(dst);
                            refs.insert(cell0, cell);
                            dst += 1 + arity;
                            cell
                        }
                    }
                }
            };
            self.heap[src] = cell;
            src += 1;
        }
        // if true || self.heap[h..].iter().filter_map(cell::hget).any(|i| i < h) {
        //     use crate::debug::P;
        //     log::debug!("twin: {} {:?}", h, P(&*self, &self.heap[h..]));
        // }
        self.h = self.heap.len();
        self.heap[h]
    }

    // Cell
    //pub fn term_twin0(&mut self, a0: Addr) -> Cell {
    //    debug_assert_eq!(self.h, self.heap.len());
    //    {
    //        let a = self.deref(a0);
    //        let cell = *self.store(a);
    //        match cell.tag() {
    //            cell::Ref => {
    //                let h = self.h;
    //                let a = addr::heap(h);
    //                let cell = cell::from_ref(a);
    //                self.heap.push(cell);
    //                self.h += 1;
    //                return cell;
    //            }
    //            cell::Con => return cell,
    //            cell::Lis | cell::Str => (),
    //        }
    //    }
    //    use crate::debug::P;
    //    fn deref(heap: &[Cell], mut i: usize) -> (usize, Cell) {
    //        loop {
    //            let cell = unsafe { *heap.get_unchecked(i) };
    //            i = match cell.tag() {
    //                cell::Ref => {
    //                    let a = unsafe { addr::from_raw(cell.value()) };
    //                    debug_assert_eq!(a.tag(), addr::Heap);
    //                    let j = a.value() as usize;
    //                    if i == j {
    //                        break (i, cell);
    //                    }
    //                    j
    //                }
    //                cell::Con | cell::Lis | cell::Str => break (i, cell),
    //            }
    //        }
    //    }
    //    #[cfg(debug_assertions)]
    //    let clone = self.heap.clone();
    //    let h = self.h;
    //    log::debug!("twin: h {}", h);
    //    self.heap.push(*self.store(self.deref(a0)));
    //    // let mut trail = Vec::new();
    //    let (mut dst, mut src) = (h + 1, h);
    //    // log::debug!("twin: {}", h);
    //    // log::debug!("twin: {} {} {:?}", src, dst, P(&*self, &self.heap[h..]));
    //    'twin: while src < dst {
    //        debug_assert!(dst - h < 1024, "{} {}", h, dst);
    //        let (mut i, mut cell) = deref(&self.heap, src);
    //        // let mut a0 = addr::heap(i);
    //        // let mut a0 = self.deref(addr::heap(src));
    //        // let mut cell = *self.store(a0);
    //        // log::debug!(
    //        //     "twin: deref-store {:?} {:?} {:?}",
    //        //     a0,
    //        //     P(&*self, cell),
    //        //     cell::is_flagged(&cell)
    //        // );
    //        log::debug!(
    //            "twin: loop {} {} {:?}  {} {:?} {:?}",
    //            src,
    //            dst,
    //            P(&*self, &self.heap[src..]),
    //            i,
    //            P(&*self, cell),
    //            cell::is_marked(&cell),
    //        );
    //        if cell::is_flagged(&cell) {
    //            while cell::is_flagged(&cell) {
    //                match cell.tag() {
    //                    cell::Ref | cell::Con | cell::Str => unreachable!(),
    //                    cell::Lis => {
    //                        let (i0, cell0) =
    //                            deref(&self.heap, cell.value() as _);
    //                        if i == i0 {
    //                            let cell = cell::from_ref(addr::heap(src));
    //                            self.heap[i] = cell;
    //                            self.heap[src] = cell;
    //                            src += 1;
    //                            continue 'twin;
    //                        }
    //                        i = i0;
    //                        cell = cell0;
    //                    } // cell::Lis => {
    //                      //     let i = cell.value() as usize;
    //                      //     let a = self.deref(addr::heap(i));
    //                      //     if a0 == a {
    //                      //         let cell = cell::from_ref(addr::heap(src));
    //                      //         self.heap[i] = cell;
    //                      //         self.heap[src] = cell;
    //                      //         src += 1;
    //                      //         continue 'twin;
    //                      //     }
    //                      //     a0 = a;
    //                      //     cell = *self.store(a0);
    //                      // }
    //                }
    //            }
    //        }
    //        match cell.tag() {
    //            cell::Ref => {
    //                let a = unsafe { addr::from_raw(cell.value()) };
    //                debug_assert_eq!(a.tag(), addr::Heap);
    //                let i = a.value() as usize;
    //                let cell = self.heap[i];
    //                debug_assert!(!cell::is_flagged(&cell));
    //                if i < h {
    //                    self.trail.extend_from_slice(&[
    //                        cell::from_ref(addr::heap(i)),
    //                        cell,
    //                    ]);
    //                    // trail.push((i, cell));
    //                    let i = a.value() as usize;
    //                    let cell = cell::from_ref(addr::heap(src));
    //                    self.heap[i] = cell;
    //                    self.heap[src] = cell;
    //                } else {
    //                    self.heap[src] = cell;
    //                }
    //            }
    //            cell::Con => (),
    //            cell::Lis => {
    //                // while cell::is_flagged(&cell) {
    //                //     match cell.tag() {
    //                //         cell::Ref | cell::Con | cell::Str => unreachable!(),
    //                //         cell::Lis => {
    //                //             let i = cell.value() as usize;
    //                //             let a = self.deref(addr::heap(i));
    //                //             if a0 == a {
    //                //                 let cell = cell::from_ref(addr::heap(src));
    //                //                 self.heap[i] = cell;
    //                //                 self.heap[src] = cell;
    //                //                 break 'inner;
    //                //                 // src += 1;
    //                //                 // continue 'twin;
    //                //             }
    //                //             a0 = a;
    //                //             cell = *self.store(a0);
    //                //         }
    //                //     }
    //                // }
    //                // log::debug!("twin: lis {:?} {:?}", a0, P(&*self, cell));
    //                let i = cell.value() as usize;
    //                if cell::is_flagged(&self.heap[i]) {
    //                    let mut cell = self.heap[i];
    //                    cell::unflag(&mut cell);
    //                    self.heap[src] = cell;
    //                } else {
    //                    if i < h {
    //                        let cell = self.heap[i];
    //                        self.trail.extend_from_slice(&[
    //                            cell::from_ref(addr::heap(i)),
    //                            cell,
    //                        ]);
    //                        // trail.push((i, cell));
    //                        let arity = 2;
    //                        let cell = cell::from_lis(dst);
    //                        self.heap.extend_from_within(i..i + arity);
    //                        self.heap[i] = cell;
    //                        cell::flag(&mut self.heap[i]);
    //                        self.heap[src] = cell;
    //                        dst += arity;
    //                    } else {
    //                        self.heap[src] = cell;
    //                    }
    //                }
    //            }
    //            cell::Str => {
    //                let i = cell.value() as usize;
    //                if cell::is_flagged(&self.heap[i]) {
    //                    let mut cell = self.heap[i];
    //                    cell::unflag(&mut cell);
    //                    self.heap[src] = cell;
    //                } else {
    //                    if i < h {
    //                        let cell = self.heap[i];
    //                        self.trail.extend_from_slice(&[
    //                            cell::from_ref(addr::heap(i)),
    //                            cell,
    //                        ]);
    //                        // trail.push((i, cell));
    //                        // debug_assert_eq!(cell.tag(), cell::Con);
    //                        let c = unsafe { con::from_raw(cell.value()) };
    //                        debug_assert_eq!(c.tag(), con::Atom);
    //                        let pi = unsafe { con::pi::from_raw(c.value()) };
    //                        let arity = *pi.arity() as usize;
    //                        let cell = cell::from_str(dst);
    //                        self.heap.extend_from_within(i..i + 1 + arity);
    //                        self.heap[i] = cell;
    //                        cell::flag(&mut self.heap[i]);
    //                        self.heap[src] = cell;
    //                        dst += 1 + arity;
    //                    } else {
    //                        self.heap[src] = cell;
    //                    }
    //                }
    //            }
    //        }
    //        log::debug!(
    //            "twin: next {} {} {:?}",
    //            src,
    //            dst,
    //            P(&*self, &self.heap[src..])
    //        );
    //        // for (i, &(u, _)) in trail.iter().enumerate() {
    //        //     for &(v, _) in trail[i + 1..].iter() {
    //        //         debug_assert_ne!(u, v);
    //        //     }
    //        // }
    //        src += 1;
    //    }
    //    // log::debug!("twin: {} {}  {:?}", src, dst, P(&*self, &self.heap[h..]));
    //    // for (i, &(u, _)) in trail.iter().enumerate() {
    //    //     for &(v, _) in trail[i + 1..].iter() {
    //    //         debug_assert_ne!(u, v);
    //    //     }
    //    // }
    //    // for (i, cell) in trail.into_iter().rev() {
    //    //     self.heap[i] = cell;
    //    // }
    //    // self.trail.drain(self.tr..).rev();
    //    while self.tr < self.trail.len() {
    //        let cell = unsafe { self.trail.pop().unwrap_unchecked() };
    //        let a = unsafe {
    //            let cell = self.trail.pop().unwrap_unchecked();
    //            debug_assert_eq!(cell.tag(), cell::Ref);
    //            addr::from_raw(cell.value())
    //        };
    //        debug_assert_eq!(a.tag(), addr::Heap);
    //        let i = a.value() as usize;
    //        self.heap[i] = cell;
    //    }
    //    log::debug!("twin: {} {:?}", h, P(&*self, &self.heap[h..]));
    //    debug_assert!(
    //        !self
    //            .heap
    //            .iter()
    //            .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell))
    //    );
    //    #[cfg(debug_assertions)]
    //    debug_assert_eq!(&self.heap[..h], clone);
    //    self.h = self.heap.len();
    //    self.heap[h]
    //}

    // Cell
    pub fn term_twin(&mut self, a0: Addr) -> Cell {
        log::trace!("twin evil");
        debug_assert_eq!(self.h, self.heap.len());
        {
            let a = self.deref(a0);
            let cell = *self.store(a);
            match cell.tag() {
                cell::Ref => {
                    let h = self.h;
                    let a = addr::heap(h);
                    let cell = cell::from_ref(a);
                    self.heap.push(cell);
                    self.h += 1;
                    return cell;
                }
                cell::Con => return cell,
                cell::Lis | cell::Str => (),
            }
        }
        fn deref(heap: &[Cell], mut i: usize) -> (usize, Cell) {
            loop {
                let cell = unsafe { *heap.get_unchecked(i) };
                i = match cell.tag() {
                    cell::Ref => {
                        let a = unsafe { addr::from_raw(cell.value()) };
                        debug_assert_eq!(a.tag(), addr::Heap);
                        let j = a.value() as usize;
                        if i == j {
                            break (i, cell);
                        }
                        j
                    }
                    cell::Con | cell::Lis | cell::Str => break (i, cell),
                }
            }
        }
        let h = self.h;
        let (mut src, mut dst) = (h, h);
        self.heap.push(*self.store(self.deref(a0)));
        dst += 1;
        'twin: while src < dst {
            let (mut i, mut cell) = deref(&self.heap, src);
            // use crate::debug::P;
            // log::debug!("twin: loop {} -> {}  {:?}", src, i, P(&*self, cell));
            if cell::is_flagged(&cell) {
                while cell::is_flagged(&cell) {
                    match cell.tag() {
                        cell::Ref | cell::Con | cell::Str => unreachable!(),
                        cell::Lis => {
                            let j = cell.value() as usize;
                            let (i0, cell0) = deref(&self.heap, j);
                            // log::debug!(
                            //     "twin: lis {} {} {:?}",
                            //     src,
                            //     i0,
                            //     P(&*self, cell0)
                            // );
                            if i == i0 {
                                debug_assert!(i < h);
                                let cell = cell::from_ref(addr::heap(src));
                                self.heap[j] = cell;
                                self.heap[src] = cell;
                                src += 1;
                                continue 'twin;
                            }
                            i = i0;
                            cell = cell0;
                        }
                    }
                }
            }
            match cell.tag() {
                cell::Ref => {
                    let a = unsafe { addr::from_raw(cell.value()) };
                    debug_assert_eq!(a.tag(), addr::Heap);
                    let i = a.value() as usize;
                    let cell = self.heap[i];
                    debug_assert!(!cell::is_flagged(&cell));
                    if i < h {
                        self.trail.extend_from_slice(&[
                            cell::from_ref(addr::heap(i)),
                            cell,
                        ]);
                        let i = a.value() as usize;
                        let cell = cell::from_ref(addr::heap(src));
                        self.heap[i] = cell;
                        self.heap[src] = cell;
                    } else {
                        self.heap[src] = cell;
                    }
                }
                cell::Con => self.heap[src] = cell,
                cell::Lis => {
                    let i = cell.value() as usize;
                    if cell::is_flagged(&self.heap[i]) {
                        let mut cell = self.heap[i];
                        cell::unflag(&mut cell);
                        self.heap[src] = cell;
                    } else {
                        if i < h {
                            let cell = self.heap[i];
                            self.trail.extend_from_slice(&[
                                cell::from_ref(addr::heap(i)),
                                cell,
                            ]);
                            let arity = 2;
                            let cell = cell::from_lis(dst);
                            self.heap.extend_from_within(i..i + arity);
                            self.heap[i] = cell;
                            cell::flag(&mut self.heap[i]);
                            self.heap[src] = cell;
                            dst += arity;
                        } else {
                            self.heap[src] = cell;
                        }
                    }
                }
                cell::Str => {
                    let i = cell.value() as usize;
                    if cell::is_flagged(&self.heap[i]) {
                        let mut cell = self.heap[i];
                        cell::unflag(&mut cell);
                        self.heap[src] = cell;
                    } else {
                        if i < h {
                            let cell = self.heap[i];
                            self.trail.extend_from_slice(&[
                                cell::from_ref(addr::heap(i)),
                                cell,
                            ]);
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            let cell = cell::from_str(dst);
                            self.heap.extend_from_within(i..i + 1 + arity);
                            self.heap[i] = cell;
                            cell::flag(&mut self.heap[i]);
                            self.heap[src] = cell;
                            dst += 1 + arity;
                        } else {
                            self.heap[src] = cell;
                        }
                    }
                }
            }
            src += 1;
        }
        // for (i, a0) in self.trail[self.tr..].iter().enumerate().step_by(2) {
        //     for a1 in self.trail[self.tr..][i + 1..].iter() {
        //         debug_assert_ne!(a0, a1);
        //     }
        // }
        // if true || self.heap[h..].iter().filter_map(cell::hget).any(|i| i < h) {
        //     use crate::debug::P;
        //     log::debug!("twin: {} {:?}", h, P(&*self, &self.heap[h..]));
        // }
        // self.trail.drain(self.tr..).rev();
        while self.tr < self.trail.len() {
            let cell = unsafe { self.trail.pop().unwrap_unchecked() };
            let a = unsafe {
                let cell = self.trail.pop().unwrap_unchecked();
                debug_assert_eq!(cell.tag(), cell::Ref);
                addr::from_raw(cell.value())
            };
            debug_assert_eq!(a.tag(), addr::Heap);
            let i = a.value() as usize;
            self.heap[i] = cell;
        }
        debug_assert!(
            !self
                .heap
                .iter()
                .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell))
        );
        self.h = self.heap.len();
        self.heap[h]
    }

    // bool
    pub fn is_acyclic(&mut self, a0: Addr) -> bool {
        let mut acyclic = true;
        let a0 = self.deref(a0);
        {
            let cell = *self.store(a0);
            match cell.tag() {
                cell::Ref | cell::Con => return acyclic,
                cell::Lis | cell::Str => (),
            }
        }
        // Functor arity.
        fn adicity(cell: Cell) -> usize {
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            match c.tag() {
                con::Flt | con::Int => 0,
                con::Atom => {
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    *pi.arity() as usize
                }
            }
        }
        assert_eq!(self.h, self.heap.len());
        // post-order coloring from left to right
        {
            fn mark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            let (mut prev, mut curr) = (root, root);
            // Marking Phase.
            'outer: loop {
                // Ascent
                '_ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    if !acyclic {
                        break;
                    }
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let a = unsafe { addr::from_raw(cell.value()) };
                            debug_assert_eq!(a.tag(), addr::Heap);
                            let i = a.value() as usize;
                            if cell::is_flagged(&heap[i]) {
                                acyclic &= curr == i;
                                break;
                            }
                            if is_marked(&heap[i]) {
                                break;
                            }
                            let next = i;
                            // Ascent
                            cell::hput(&mut heap[curr], prev);
                            prev = curr;
                            curr = next
                        }
                        cell::Con => break,
                        cell::Lis => {
                            let i = cell.value() as usize;
                            let arity = 2;
                            if acyclic {
                                acyclic = !heap[i..][..arity]
                                    .iter()
                                    .any(cell::is_flagged)
                            }
                            if heap[i..][..arity].iter().all(|cell| {
                                cell::is_flagged(cell) || is_marked(cell)
                            }) {
                                break;
                            }
                            let next = match heap[i..][..arity]
                                .iter()
                                .enumerate()
                                .find_map(|(j, cell)| match cell {
                                    cell if cell::is_flagged(cell) => None,
                                    cell if is_marked(cell) => None,
                                    _ => Some(i + j),
                                }) {
                                Some(next) => {
                                    if next == i {
                                        mark(&mut heap[curr]);
                                    }
                                    next
                                }
                                None => break,
                            };
                            // Ascent
                            cell::hput(&mut heap[curr], prev);
                            prev = curr;
                            curr = next
                        }
                        cell::Str => {
                            let i = cell.value() as usize;
                            if cell::is_flagged(&heap[i]) {
                                acyclic = false;
                                break;
                            }
                            if is_marked(&heap[i]) {
                                break;
                            }
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            if acyclic {
                                acyclic = !heap[i + 1..][..arity]
                                    .iter()
                                    .any(cell::is_flagged)
                            }
                            let next = heap[i + 1..][..arity]
                                .iter()
                                .enumerate()
                                .find_map(|(j, cell)| match cell {
                                    cell if cell::is_flagged(cell) => None,
                                    cell if is_marked(cell) => None,
                                    _ => Some(i + 1 + j),
                                })
                                .unwrap_or(i);
                            cell::flag(&mut heap[i]);
                            // Ascent
                            cell::hput(&mut heap[curr], prev);
                            prev = curr;
                            curr = next
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    mark(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    // Next
                    match heap[prev].tag() {
                        cell::Lis => {
                            if is_marked(&heap[prev]) {
                                unmark(&mut heap[prev]);
                                curr += 1;
                                if acyclic
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    break 'descent;
                                }
                            }
                            curr -= 1
                            // continue 'descent
                        }
                        cell::Str => {
                            let cell = heap[curr];
                            match cell.tag() {
                                cell::Con if adicity(cell) > 0 => {
                                    mark(&mut heap[curr - 1])
                                    // continue 'descent
                                }
                                _ => {
                                    let (i, arity) = heap[..curr]
                                        .iter()
                                        .enumerate()
                                        .rev()
                                        .find_map(|(i, &cell)| {
                                            match cell.tag() {
                                                cell::Con => {
                                                    let arity = adicity(cell);
                                                    if arity > 0 {
                                                        Some((i, arity))
                                                    } else {
                                                        None
                                                    }
                                                }
                                                _ => None,
                                            }
                                        })
                                        .unwrap();
                                    match heap[i + 1..][..arity]
                                        .iter()
                                        .enumerate()
                                        // .skip(curr - i)
                                        .find_map(|(j, cell)| match cell {
                                            _ if !acyclic => None,
                                            cell if cell::is_flagged(cell) => {
                                                None
                                            }
                                            cell if is_marked(cell) => None,
                                            _ => Some(i + 1 + j),
                                        }) {
                                        Some(next) => {
                                            curr = next;
                                            break 'descent;
                                        }
                                        None => {
                                            cell::unflag(&mut heap[i]);
                                            // mark(&mut heap[i - 1]);
                                            mark(&mut heap[i]);
                                            curr = i
                                            // continue 'descent
                                        }
                                    }
                                }
                            }
                        }
                        _ => (),
                    }
                    // Descent
                    let hold = cell::hput(&mut heap[prev], curr).unwrap();
                    curr = prev;
                    prev = hold
                }
            }
            // debug_assert!(heap[root] == cell);
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            self.heap.truncate(self.h);
            debug_assert!(!self.heap.iter().any(cell::is_flagged));
        }
        {
            fn mark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                !cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            let (mut prev, mut curr) = (root, root);
            // Marking Phase.
            'outer: loop {
                // Ascent
                '_ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let a = unsafe { addr::from_raw(cell.value()) };
                            assert_eq!(a.tag(), addr::Heap);
                            let i = a.value() as usize;
                            if cell::is_flagged(&heap[i]) {
                                break;
                            }
                            if is_marked(&heap[i]) {
                                break;
                            }
                            let next = i;
                            // Ascent
                            cell::hput(&mut heap[curr], prev);
                            prev = curr;
                            curr = next
                        }
                        cell::Con => break,
                        cell::Lis => {
                            let i = cell.value() as usize;
                            let arity = 2;
                            if heap[i..][..arity].iter().all(|cell| {
                                cell::is_flagged(cell) || is_marked(cell)
                            }) {
                                break;
                            }
                            let next = match heap[i..][..arity]
                                .iter()
                                .enumerate()
                                .find_map(|(j, cell)| match cell {
                                    cell if cell::is_flagged(cell) => None,
                                    cell if is_marked(cell) => None,
                                    _ => Some(i + j),
                                }) {
                                Some(next) => {
                                    if next == i {
                                        mark(&mut heap[curr]);
                                    }
                                    next
                                }
                                None => break,
                            };
                            // Ascent
                            cell::hput(&mut heap[curr], prev);
                            prev = curr;
                            curr = next
                        }
                        cell::Str => {
                            let i = cell.value() as usize;
                            if cell::is_flagged(&heap[i]) {
                                break;
                            }
                            if is_marked(&heap[i]) {
                                break;
                            }
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            let next = heap[i + 1..][..arity]
                                .iter()
                                .enumerate()
                                .find_map(|(j, cell)| match cell {
                                    cell if cell::is_flagged(cell) => None,
                                    cell if is_marked(cell) => None,
                                    _ => Some(i + 1 + j),
                                })
                                .unwrap_or(i);
                            cell::flag(&mut heap[i]);
                            // Ascent
                            cell::hput(&mut heap[curr], prev);
                            prev = curr;
                            curr = next
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    mark(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    // Next
                    match heap[prev].tag() {
                        cell::Lis => {
                            if is_marked(&heap[prev]) {
                                unmark(&mut heap[prev]);
                                curr += 1;
                                if true
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    break 'descent;
                                }
                            }
                            curr -= 1
                            // continue 'descent
                        }
                        cell::Str => {
                            let cell = heap[curr];
                            match cell.tag() {
                                cell::Con if adicity(cell) > 0 => {
                                    mark(&mut heap[curr - 1])
                                    // continue 'descent
                                }
                                _ => {
                                    let (i, arity) = heap[..curr]
                                        .iter()
                                        .enumerate()
                                        .rev()
                                        .find_map(|(i, &cell)| {
                                            match cell.tag() {
                                                cell::Con => {
                                                    let arity = adicity(cell);
                                                    if arity > 0 {
                                                        Some((i, arity))
                                                    } else {
                                                        None
                                                    }
                                                }
                                                _ => None,
                                            }
                                        })
                                        .unwrap();
                                    match heap[i + 1..][..arity]
                                        .iter()
                                        .enumerate()
                                        // .skip(curr - i)
                                        .find_map(|(j, cell)| match cell {
                                            cell if cell::is_flagged(cell) => {
                                                None
                                            }
                                            cell if is_marked(cell) => None,
                                            _ => Some(i + 1 + j),
                                        }) {
                                        Some(next) => {
                                            curr = next;
                                            break 'descent;
                                        }
                                        None => {
                                            cell::unflag(&mut heap[i]);
                                            // mark(&mut heap[i - 1]);
                                            mark(&mut heap[i]);
                                            curr = i
                                            // continue 'descent
                                        }
                                    }
                                }
                            }
                        }
                        _ => (),
                    }
                    // Descent
                    let hold = cell::hput(&mut heap[prev], curr).unwrap();
                    curr = prev;
                    prev = hold
                }
            }
            // debug_assert!(heap[root] == cell);
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            self.heap.truncate(self.h);
            debug_assert!(!self.heap.iter().any(cell::is_flagged));
        }
        debug_assert!(
            !self
                .heap
                .iter()
                .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell))
        );
        acyclic
    }

    pub fn is_ground(&mut self, a0: Addr) -> bool {
        self.post_order_path(a0, |side| {
            if side.is_left() {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        })
        .is_continue()
    }

    #[allow(dead_code)]
    // ()
    pub(crate) fn pre_order_walk<F>(
        &mut self,
        a0: Addr,
        mut f: F,
    ) -> ControlFlow<(), ()>
    where
        F: FnMut(Either<Addr, (con::Con, usize)>) -> ControlFlow<(), ()>,
    {
        use core::cmp;

        let a0 = self.deref(a0);
        {
            let cell = *self.store(a0);
            match cell.tag() {
                cell::Ref => {
                    let a = unsafe { addr::from_raw(cell.value()) };
                    return f(Either::Left(a));
                }
                cell::Con => {
                    let arity = 0;
                    let c = unsafe { con::from_raw(cell.value()) };
                    return f(Either::Right((c, arity)));
                }
                cell::Lis | cell::Str => (),
            }
        }
        // assert!(self.h == self.heap.len());
        let h = self.heap.len();
        let mut ctlf = ControlFlow::Continue(());
        // Functor arity.
        fn adicity(cell: Cell) -> usize {
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            match c.tag() {
                con::Flt | con::Int => 0,
                con::Atom => {
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    *pi.arity() as usize
                }
            }
        }
        // pre-order walk from left to right
        {
            // debug_assert!(!self.heap.iter().any(cell::is_flagged));
            fn mark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            // unmark(&mut heap[root]);
            let (mut prev, mut curr, mut next) =
                (None, root, cell::hget(&heap[root]));
            // Marking Phase.
            'outer: loop {
                // Ascent
                'ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    if ctlf.is_continue() {
                        let cell = heap[curr];
                        match cell.tag() {
                            cell::Ref => {
                                let i = next.unwrap();
                                if curr == i {
                                    let a = addr::heap(i);
                                    ctlf = f(Either::Left(a));
                                }
                            }
                            cell::Con => {
                                debug_assert_eq!(adicity(cell), 0);
                                let arity = 0;
                                let c = unsafe { con::from_raw(cell.value()) };
                                ctlf = f(Either::Right((c, arity)));
                            }
                            cell::Lis => {
                                let dot = con::Atom::try_from(".").unwrap();
                                {
                                    let c = con::from_atom(dot);
                                    let arity = 2;
                                    ctlf = f(Either::Right((c, arity)));
                                }
                            }
                            cell::Str => {
                                let i = next.unwrap();
                                let cell = heap[i];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = unsafe { con::from_raw(cell.value()) };
                                debug_assert_eq!(c.tag(), con::Atom);
                                let pi =
                                    unsafe { con::pi::from_raw(c.value()) };
                                {
                                    let c = con::from_atom(pi.name());
                                    let arity = *pi.arity() as usize;
                                    ctlf = f(Either::Right((c, arity)));
                                }
                            }
                        }
                        if ctlf.is_break() {
                            break 'ascent;
                        }
                    }
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            if curr == i {
                                break 'ascent;
                            }
                            let hold = cell::hput(&mut heap[i], curr);
                            prev = Some(curr);
                            curr = i;
                            next = hold;
                            // continue 'ascent
                        }
                        cell::Con => break 'ascent,
                        cell::Lis => {
                            let i = next.unwrap();
                            let arity = 2;
                            let len = cmp::min(heap[..root][i..].len(), arity);
                            // if heap[i..][..len].iter().all(|cell| {
                            //     cell::is_flagged(cell) || is_marked(cell)
                            // }) {
                            //     break 'ascent;
                            // }
                            match heap[i..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    if j == 0 {
                                        mark(&mut heap[curr]);
                                    }
                                    let k = i + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => break 'ascent,
                            }
                            // continue 'ascent
                        }
                        cell::Str => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            cell::flag(&mut heap[i]);
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            match heap[i + 1..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    let k = i + 1 + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => {
                                    // cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    break 'ascent;
                                }
                            }
                            // continue 'ascent
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    let Some(p) = prev else { unreachable!() };
                    let cell = heap[p];
                    match cell.tag() {
                        cell::Ref => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Con => unreachable!(),
                        cell::Lis => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            if is_marked(&heap[p]) {
                                unmark(&mut heap[p]);
                                curr += 1;
                                if ctlf.is_continue()
                                    && curr < root
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    let k = curr;
                                    curr = p;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                            }
                            curr -= 1;
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Str => {
                            let (i, arity) = heap[..curr]
                                .iter()
                                .enumerate()
                                .rev()
                                .find_map(|(i, &cell)| match cell.tag() {
                                    cell::Con => {
                                        let arity = adicity(cell);
                                        if arity > 0 {
                                            Some((i, arity))
                                        } else {
                                            None
                                        }
                                    }
                                    _ => None,
                                })
                                .unwrap();
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            let s = curr - (i + 1) + 1;
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            curr = p;
                            match heap[i + 1..][..len].iter().skip(s).position(
                                |cell| {
                                    ctlf.is_continue()
                                        && !cell::is_flagged(cell)
                                        && !is_marked(cell)
                                },
                            ) {
                                Some(j) => {
                                    let k = i + 1 + s + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                                None => {
                                    // cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    // Descent
                                    next = Some(i);
                                    curr = p;
                                    prev = cell::hget(&heap[curr]); /* leap of faith */
                                    // if hold != next {
                                    //     prev = hold;
                                    // } else {
                                    //     prev = None;
                                    // }
                                }
                            }
                            // continue 'descent
                        }
                    }
                }
            }
            // debug_assert!(heap[root] == cell);
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            self.heap.truncate(h);
            debug_assert!(!self.heap.iter().any(cell::is_flagged));
        }
        debug_assert!(
            !self
                .heap
                .iter()
                .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell))
        );
        // assert!(
        //     self.heap == heap,
        //     "{} {} {}",
        //     heap.len(),
        //     self.h,
        //     self.heap.len()
        // );
        ctlf
    }

    // pub(crate) fn pre_order_walk<F>(
    //     &mut self,
    //     a0: Addr,
    //     mut f: F,
    // ) -> ControlFlow<(), ()>
    // where
    //     F: FnMut(Cell) -> ControlFlow<(), ()>,
    // {
    //     {
    //         let a0 = self.deref(a0);
    //         let cell = *self.store(a0);
    //         match cell.tag() {
    //             cell::Ref | cell::Con => return f(cell),
    //             cell::Lis | cell::Str => (),
    //         }
    //     }
    //     assert!(self.h == self.heap.len());
    //     let h = self.heap.len();
    //     let mut ctlf = ControlFlow::Continue(());
    //     // Functor arity.
    //     fn adicity(cell: Cell) -> usize {
    //         assert_eq!(cell.tag(), cell::Con);
    //         let c = unsafe { con::from_raw(cell.value()) };
    //         match c.tag() {
    //             con::Flt | con::Int => 0,
    //             con::Atom => {
    //                 let pi = unsafe { con::pi::from_raw(c.value()) };
    //                 *pi.arity() as usize
    //             }
    //         }
    //     }
    //     let heap = self.heap.clone();
    //     // pre-order left right
    //     {
    //         fn mark(cell: &mut Cell) {
    //             cell::mark(cell)
    //         }
    //         fn unmark(cell: &mut Cell) {
    //             cell::unmark(cell)
    //         }
    //         fn is_marked(cell: &Cell) -> bool {
    //             cell::is_marked(cell)
    //         }
    //         // Initial Phase.
    //         let cell = *self.store(a0);
    //         let heap = &mut self.heap;
    //         let root = heap.len();
    //         // heap.extend_from_slice(&[cell, cell::from_ref(addr::heap(root))]);
    //         // let (mut prev, mut curr) = (root + 1, root);
    //         heap.push(cell);
    //         let (mut prev, mut curr) = (root, root);
    //         // Marking Phase.
    //         'outer: loop {
    //             // Ascent
    //             '_ascent: while !cell::is_flagged(&heap[curr]) {
    //                 if ctlf.is_continue() {
    //                     let cell = heap[curr];
    //                     match cell.tag() {
    //                         cell::Ref => {
    //                             let a = unsafe { addr::from_raw(cell.value()) };
    //                             let (addr::Heap, i) = a.into() else {
    //                                 unreachable!()
    //                             };
    //                             if curr == i {
    //                                 ctlf = f(cell);
    //                             }
    //                         }
    //                         cell::Con | cell::Lis | cell::Str => ctlf = f(cell),
    //                     }
    //                 }
    //                 cell::flag(&mut heap[curr]);
    //                 if ctlf.is_break() {
    //                     break;
    //                 }
    //                 let cell = heap[curr];
    //                 match cell.tag() {
    //                     cell::Ref => {
    //                         let a = unsafe { addr::from_raw(cell.value()) };
    //                         let (addr::Heap, i) = a.into() else {
    //                             unreachable!()
    //                         };
    //                         if cell::is_flagged(&heap[i]) {
    //                             break;
    //                         }
    //                         if is_marked(&heap[i]) {
    //                             break;
    //                         }
    //                         let next = i;
    //                         // Ascent
    //                         cell::hput(&mut heap[curr], prev);
    //                         prev = curr;
    //                         curr = next
    //                     }
    //                     cell::Con => break,
    //                     cell::Lis => {
    //                         let i = cell.value() as usize;
    //                         let arity = 2;
    //                         // let heap = &mut heap[..root];
    //                         // let len = cmp::min(heap[i + 1..].len(), arity);
    //                         if heap[i..][..arity].iter().all(|cell| {
    //                             cell::is_flagged(cell) || is_marked(cell)
    //                         }) {
    //                             break;
    //                         }
    //                         let next = match heap[i..][..arity]
    //                             .iter()
    //                             .enumerate()
    //                             .find_map(|(j, cell)| match cell {
    //                                 cell if cell::is_flagged(cell) => None,
    //                                 cell if is_marked(cell) => None,
    //                                 _ => Some(i + j),
    //                             }) {
    //                             Some(next) => {
    //                                 if next == i {
    //                                     mark(&mut heap[curr]);
    //                                 }
    //                                 next
    //                             }
    //                             None => break,
    //                         };
    //                         // Ascent
    //                         cell::hput(&mut heap[curr], prev);
    //                         prev = curr;
    //                         curr = next
    //                     }
    //                     cell::Str => {
    //                         let i = cell.value() as usize;
    //                         if cell::is_flagged(&heap[i]) {
    //                             break;
    //                         }
    //                         if is_marked(&heap[i]) {
    //                             break;
    //                         }
    //                         let cell = heap[i];
    //                         debug_assert_eq!(cell.tag(), cell::Con);
    //                         let c = unsafe { con::from_raw(cell.value()) };
    //                         debug_assert_eq!(c.tag(), con::Atom);
    //                         let pi = unsafe { con::pi::from_raw(c.value()) };
    //                         let arity = *pi.arity() as usize;
    //                         // let heap = &mut heap[..root];
    //                         // let len = cmp::min(heap[i + 1..].len(), arity);
    //                         let next = heap[i + 1..][..arity]
    //                             .iter()
    //                             .enumerate()
    //                             .find_map(|(j, cell)| match cell {
    //                                 cell if cell::is_flagged(cell) => None,
    //                                 cell if is_marked(cell) => None,
    //                                 _ => Some(i + 1 + j),
    //                             })
    //                             .unwrap_or(i);
    //                         cell::flag(&mut heap[i]);
    //                         // Ascent
    //                         cell::hput(&mut heap[curr], prev);
    //                         prev = curr;
    //                         curr = next
    //                     }
    //                 }
    //             }
    //             // Descent
    //             'descent: while cell::is_flagged(&heap[curr]) {
    //                 cell::unflag(&mut heap[curr]);
    //                 mark(&mut heap[curr]);
    //                 if curr == root {
    //                     break 'outer;
    //                 }
    //                 // Next
    //                 match heap[prev].tag() {
    //                     cell::Lis => {
    //                         if is_marked(&heap[prev]) {
    //                             unmark(&mut heap[prev]);
    //                             curr += 1;
    //                             if ctlf.is_continue()
    //                                 && !cell::is_flagged(&heap[curr])
    //                                 && !is_marked(&heap[curr])
    //                                 // && curr < root
    //                             {
    //                                 break 'descent;
    //                             }
    //                         }
    //                         curr -= 1
    //                         // continue 'descent
    //                     }
    //                     cell::Str => {
    //                         let cell = heap[curr];
    //                         match cell.tag() {
    //                             cell::Con if adicity(cell) > 0 => {
    //                                 mark(&mut heap[curr - 1])
    //                                 // continue 'descent
    //                             }
    //                             _ => {
    //                                 let (i, arity) = heap[..curr]
    //                                     .iter()
    //                                     .enumerate()
    //                                     .rev()
    //                                     .find_map(|(i, &cell)| {
    //                                         match cell.tag() {
    //                                             cell::Con => {
    //                                                 let arity = adicity(cell);
    //                                                 if adicity(cell) > 0 {
    //                                                     Some((i, arity))
    //                                                 } else {
    //                                                     None
    //                                                 }
    //                                             }
    //                                             _ => None,
    //                                         }
    //                                     })
    //                                     .unwrap();
    //                                 // let heap = &mut heap[..root];
    //                                 // let len =
    //                                 //     cmp::min(heap[i + 1..].len(), arity);
    //                                 match heap[i + 1..][..arity]
    //                                     .iter()
    //                                     .enumerate()
    //                                     // .skip(curr - i)
    //                                     .find_map(|(j, cell)| match cell {
    //                                         _ if ctlf.is_break() => None,
    //                                         cell if cell::is_flagged(cell) => {
    //                                             None
    //                                         }
    //                                         cell if is_marked(cell) => None,
    //                                         _ => Some(i + 1 + j),
    //                                     }) {
    //                                     Some(next) => {
    //                                         curr = next;
    //                                         break 'descent;
    //                                     }
    //                                     None => {
    //                                         cell::unflag(&mut heap[i]);
    //                                         mark(&mut heap[i]);
    //                                         // mark(&mut heap[i - 1]);
    //                                         curr = i
    //                                         // continue 'descent
    //                                     }
    //                                 }
    //                             }
    //                         }
    //                     }
    //                     _ => (),
    //                 }
    //                 // Descent
    //                 let hold = cell::hput(&mut heap[prev], curr).unwrap();
    //                 curr = prev;
    //                 prev = hold
    //             }
    //         }
    //         // debug_assert!(heap[root] == cell);
    //         debug_assert_eq!(heap[root].tag(), cell.tag());
    //         debug_assert_eq!(heap[root].value(), cell.value());
    //         self.heap.truncate(h);
    //     }
    //     {
    //         fn mark(cell: &mut Cell) {
    //             cell::unmark(cell)
    //         }
    //         fn unmark(cell: &mut Cell) {
    //             cell::mark(cell)
    //         }
    //         fn is_marked(cell: &Cell) -> bool {
    //             !cell::is_marked(cell)
    //         }
    //         // Initial Phase.
    //         let cell = *self.store(a0);
    //         let heap = &mut self.heap;
    //         let root = heap.len();
    //         // heap.extend_from_slice(&[cell, cell::from_ref(addr::heap(root))]);
    //         // let (mut prev, mut curr) = (root + 1, root);
    //         heap.push(cell);
    //         let (mut prev, mut curr) = (root, root);
    //         // Marking Phase.
    //         'outer: loop {
    //             // Ascent
    //             '_ascent: while !cell::is_flagged(&heap[curr]) {
    //                 cell::flag(&mut heap[curr]);
    //                 let cell = heap[curr];
    //                 match cell.tag() {
    //                     cell::Ref => {
    //                         let a = unsafe { addr::from_raw(cell.value()) };
    //                         let (addr::Heap, i) = a.into() else {
    //                             unreachable!()
    //                         };
    //                         if cell::is_flagged(&heap[i]) {
    //                             break;
    //                         }
    //                         if is_marked(&heap[i]) {
    //                             break;
    //                         }
    //                         let next = i;
    //                         // Ascent
    //                         cell::hput(&mut heap[curr], prev);
    //                         prev = curr;
    //                         curr = next
    //                     }
    //                     cell::Con => break,
    //                     cell::Lis => {
    //                         let i = cell.value() as usize;
    //                         let arity = 2;
    //                         if heap[i..][..arity].iter().all(|cell| {
    //                             cell::is_flagged(cell) || is_marked(cell)
    //                         }) {
    //                             break;
    //                         }
    //                         let next = match heap[i..][..arity]
    //                             .iter()
    //                             .enumerate()
    //                             .find_map(|(j, cell)| match cell {
    //                                 cell if cell::is_flagged(cell) => None,
    //                                 cell if is_marked(cell) => None,
    //                                 _ => Some(i + j),
    //                             }) {
    //                             Some(next) => {
    //                                 if next == i {
    //                                     mark(&mut heap[curr]);
    //                                 }
    //                                 next
    //                             }
    //                             None => break,
    //                         };
    //                         // Ascent
    //                         cell::hput(&mut heap[curr], prev);
    //                         prev = curr;
    //                         curr = next
    //                     }
    //                     cell::Str => {
    //                         let i = cell.value() as usize;
    //                         if cell::is_flagged(&heap[i]) {
    //                             break;
    //                         }
    //                         if is_marked(&heap[i]) {
    //                             break;
    //                         }
    //                         let cell = heap[i];
    //                         debug_assert_eq!(cell.tag(), cell::Con);
    //                         let c = unsafe { con::from_raw(cell.value()) };
    //                         debug_assert_eq!(c.tag(), con::Atom);
    //                         let pi = unsafe { con::pi::from_raw(c.value()) };
    //                         let arity = *pi.arity() as usize;
    //                         let next = heap[i + 1..][..arity]
    //                             .iter()
    //                             .enumerate()
    //                             .find_map(|(j, cell)| match cell {
    //                                 cell if cell::is_flagged(cell) => None,
    //                                 cell if is_marked(cell) => None,
    //                                 _ => Some(i + 1 + j),
    //                             })
    //                             .unwrap_or(i);
    //                         cell::flag(&mut heap[i]);
    //                         // Ascent
    //                         cell::hput(&mut heap[curr], prev);
    //                         prev = curr;
    //                         curr = next
    //                     }
    //                 }
    //             }
    //             // Descent
    //             'descent: while cell::is_flagged(&heap[curr]) {
    //                 cell::unflag(&mut heap[curr]);
    //                 mark(&mut heap[curr]);
    //                 if curr == root {
    //                     break 'outer;
    //                 }
    //                 // Next
    //                 match heap[prev].tag() {
    //                     cell::Lis => {
    //                         if is_marked(&heap[prev]) {
    //                             unmark(&mut heap[prev]);
    //                             curr += 1;
    //                             if true
    //                                 && !cell::is_flagged(&heap[curr])
    //                                 && !is_marked(&heap[curr])
    //                             {
    //                                 break 'descent;
    //                             }
    //                         }
    //                         curr -= 1
    //                         // continue 'descent
    //                     }
    //                     cell::Str => {
    //                         let cell = heap[curr];
    //                         match cell.tag() {
    //                             cell::Con if adicity(cell) > 0 => {
    //                                 mark(&mut heap[curr - 1])
    //                                 // continue 'descent
    //                             }
    //                             _ => {
    //                                 let (i, arity) = heap[..curr]
    //                                     .iter()
    //                                     .enumerate()
    //                                     .rev()
    //                                     .find_map(|(i, &cell)| {
    //                                         match cell.tag() {
    //                                             cell::Con => {
    //                                                 let arity = adicity(cell);
    //                                                 if adicity(cell) > 0 {
    //                                                     Some((i, arity))
    //                                                 } else {
    //                                                     None
    //                                                 }
    //                                             }
    //                                             _ => None,
    //                                         }
    //                                     })
    //                                     .unwrap();
    //                                 match heap[i + 1..][..arity]
    //                                     .iter()
    //                                     .enumerate()
    //                                     // .skip(curr - i)
    //                                     .find_map(|(j, cell)| match cell {
    //                                         cell if cell::is_flagged(cell) => {
    //                                             None
    //                                         }
    //                                         cell if is_marked(cell) => None,
    //                                         _ => Some(i + 1 + j),
    //                                     }) {
    //                                     Some(next) => {
    //                                         curr = next;
    //                                         break 'descent;
    //                                     }
    //                                     None => {
    //                                         cell::unflag(&mut heap[i]);
    //                                         mark(&mut heap[i]);
    //                                         // mark(&mut heap[i - 1]);
    //                                         curr = i
    //                                         // continue 'descent
    //                                     }
    //                                 }
    //                             }
    //                         }
    //                     }
    //                     _ => (),
    //                 }
    //                 // Descent
    //                 let hold = cell::hput(&mut heap[prev], curr).unwrap();
    //                 curr = prev;
    //                 prev = hold
    //             }
    //         }
    //         // debug_assert!(heap[root] == cell);
    //         debug_assert_eq!(heap[root].tag(), cell.tag());
    //         debug_assert_eq!(heap[root].value(), cell.value());
    //         self.heap.truncate(h);
    //     }
    //     assert!(!self
    //         .heap
    //         .iter()
    //         .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell)));
    //     assert!(
    //         self.heap == heap,
    //         "{} {} {}",
    //         heap.len(),
    //         self.h,
    //         self.heap.len()
    //     );
    //     ctlf
    // }

    #[allow(dead_code)]
    // ()
    pub(crate) fn pre_order_path<F>(
        &mut self,
        a0: Addr,
        mut f: F,
    ) -> ControlFlow<(), ()>
    where
        F: FnMut(Either<Addr, (con::Con, usize)>) -> ControlFlow<(), ()>,
    {
        use core::cmp;

        let a0 = self.deref(a0);
        {
            let cell = *self.store(a0);
            match cell.tag() {
                cell::Ref => {
                    let a = unsafe { addr::from_raw(cell.value()) };
                    return f(Either::Left(a));
                }
                cell::Con => {
                    let arity = 0;
                    let c = unsafe { con::from_raw(cell.value()) };
                    return f(Either::Right((c, arity)));
                }
                cell::Lis | cell::Str => (),
            }
        }
        // assert!(self.h == self.heap.len());
        let h = self.heap.len();
        let mut ctlf = ControlFlow::Continue(());
        // Functor arity.
        fn adicity(cell: Cell) -> usize {
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            match c.tag() {
                con::Flt | con::Int => 0,
                con::Atom => {
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    *pi.arity() as usize
                }
            }
        }
        // pre-order coloring from left to right
        {
            // debug_assert!(!self.heap.iter().any(cell::is_flagged));
            fn mark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            unmark(&mut heap[root]);
            let (mut prev, mut curr, mut next) =
                (None, root, cell::hget(&heap[root]));
            // Marking Phase.
            'outer: loop {
                // Ascent
                'ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    if ctlf.is_continue() && !is_marked(&heap[curr]) {
                        let cell = heap[curr];
                        match cell.tag() {
                            cell::Ref => {
                                let i = next.unwrap();
                                if curr == i {
                                    let a = addr::heap(i);
                                    ctlf = f(Either::Left(a));
                                }
                            }
                            cell::Con => {
                                debug_assert_eq!(adicity(cell), 0);
                                let arity = 0;
                                let c = unsafe { con::from_raw(cell.value()) };
                                ctlf = f(Either::Right((c, arity)));
                            }
                            cell::Lis => {
                                let dot = con::Atom::try_from(".").unwrap();
                                {
                                    let c = con::from_atom(dot);
                                    let arity = 2;
                                    ctlf = f(Either::Right((c, arity)));
                                }
                            }
                            cell::Str => {
                                let i = next.unwrap();
                                let cell = heap[i];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = unsafe { con::from_raw(cell.value()) };
                                debug_assert_eq!(c.tag(), con::Atom);
                                let pi =
                                    unsafe { con::pi::from_raw(c.value()) };
                                {
                                    let c = con::from_atom(pi.name());
                                    let arity = *pi.arity() as usize;
                                    ctlf = f(Either::Right((c, arity)));
                                }
                            }
                        }
                        if ctlf.is_break() {
                            break 'ascent;
                        }
                    }
                    mark(&mut heap[curr]);
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            if curr == i {
                                break 'ascent;
                            }
                            let hold = cell::hput(&mut heap[i], curr);
                            prev = Some(curr);
                            curr = i;
                            next = hold;
                            // continue 'ascent
                        }
                        cell::Con => break 'ascent,
                        cell::Lis => {
                            let i = next.unwrap();
                            let arity = 2;
                            let len = cmp::min(heap[..root][i..].len(), arity);
                            // if heap[i..][..len].iter().all(|cell| {
                            //     cell::is_flagged(cell) || is_marked(cell)
                            // }) {
                            //     break 'ascent;
                            // }
                            match heap[i..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    if j == 0 {
                                        mark(&mut heap[curr]);
                                    }
                                    let k = i + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => break 'ascent,
                            }
                            // continue 'ascent
                        }
                        cell::Str => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            cell::flag(&mut heap[i]);
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            match heap[i + 1..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    let k = i + 1 + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => {
                                    // cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    // mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    break 'ascent;
                                }
                            }
                            // continue 'ascent
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    let Some(p) = prev else { unreachable!() };
                    let cell = heap[p];
                    match cell.tag() {
                        cell::Ref => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Con => unreachable!(),
                        cell::Lis => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            if is_marked(&heap[p]) {
                                unmark(&mut heap[p]);
                                curr += 1;
                                if ctlf.is_continue()
                                    && curr < root
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    let k = curr;
                                    curr = p;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                            }
                            curr -= 1;
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Str => {
                            let (i, arity) = heap[..curr]
                                .iter()
                                .enumerate()
                                .rev()
                                .find_map(|(i, &cell)| match cell.tag() {
                                    cell::Con => {
                                        let arity = adicity(cell);
                                        if arity > 0 {
                                            Some((i, arity))
                                        } else {
                                            None
                                        }
                                    }
                                    _ => None,
                                })
                                .unwrap();
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            let s = curr - (i + 1) + 1;
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            curr = p;
                            match heap[i + 1..][..len].iter().skip(s).position(
                                |cell| {
                                    ctlf.is_continue()
                                        && !cell::is_flagged(cell)
                                        && !is_marked(cell)
                                },
                            ) {
                                Some(j) => {
                                    let k = i + 1 + s + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                                None => {
                                    // cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    // mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    // Descent
                                    next = Some(i);
                                    curr = p;
                                    prev = cell::hget(&heap[curr]); /* leap of faith */
                                    // if hold != next {
                                    //     prev = hold;
                                    // } else {
                                    //     prev = None;
                                    // }
                                }
                            }
                            // continue 'descent
                        }
                    }
                }
            }
            // debug_assert!(heap[root] == cell);
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            self.heap.truncate(h);
            debug_assert!(!self.heap.iter().any(cell::is_flagged));
        }
        {
            // debug_assert!(!self.heap.iter().any(cell::is_flagged));
            fn mark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                !cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            unmark(&mut heap[root]);
            let (mut prev, mut curr, mut next) =
                (None, root, cell::hget(&heap[root]));
            // Marking Phase.
            'outer: loop {
                // Ascent
                'ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    mark(&mut heap[curr]);
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            if curr == i {
                                break 'ascent;
                            }
                            let hold = cell::hput(&mut heap[i], curr);
                            prev = Some(curr);
                            curr = i;
                            next = hold;
                            // continue 'ascent
                        }
                        cell::Con => break 'ascent,
                        cell::Lis => {
                            let i = next.unwrap();
                            let arity = 2;
                            let len = cmp::min(heap[..root][i..].len(), arity);
                            // if heap[i..][..len].iter().all(|cell| {
                            //     cell::is_flagged(cell) || is_marked(cell)
                            // }) {
                            //     break 'ascent;
                            // }
                            match heap[i..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    if j == 0 {
                                        mark(&mut heap[curr]);
                                    }
                                    let k = i + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => break 'ascent,
                            }
                            // continue 'ascent
                        }
                        cell::Str => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            cell::flag(&mut heap[i]);
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            match heap[i + 1..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    let k = i + 1 + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => {
                                    // cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    // mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    break 'ascent;
                                }
                            }
                            // continue 'ascent
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    let Some(p) = prev else { unreachable!() };
                    let cell = heap[p];
                    match cell.tag() {
                        cell::Ref => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Con => unreachable!(),
                        cell::Lis => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            if is_marked(&heap[p]) {
                                unmark(&mut heap[p]);
                                curr += 1;
                                if ctlf.is_continue()
                                    && curr < root
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    let k = curr;
                                    curr = p;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                            }
                            curr -= 1;
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Str => {
                            let (i, arity) = heap[..curr]
                                .iter()
                                .enumerate()
                                .rev()
                                .find_map(|(i, &cell)| match cell.tag() {
                                    cell::Con => {
                                        let arity = adicity(cell);
                                        if arity > 0 {
                                            Some((i, arity))
                                        } else {
                                            None
                                        }
                                    }
                                    _ => None,
                                })
                                .unwrap();
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            let s = curr - (i + 1) + 1;
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            curr = p;
                            match heap[i + 1..][..len].iter().skip(s).position(
                                |cell| {
                                    ctlf.is_continue()
                                        && !cell::is_flagged(cell)
                                        && !is_marked(cell)
                                },
                            ) {
                                Some(j) => {
                                    let k = i + 1 + s + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                                None => {
                                    // cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    // mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    // Descent
                                    next = Some(i);
                                    curr = p;
                                    prev = cell::hget(&heap[curr]); /* leap of faith */
                                    // if hold != next {
                                    //     prev = hold;
                                    // } else {
                                    //     prev = None;
                                    // }
                                }
                            }
                            // continue 'descent
                        }
                    }
                }
            }
            // debug_assert!(heap[root] == cell);
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            self.heap.truncate(h);
            debug_assert!(!self.heap.iter().any(cell::is_flagged));
        }
        debug_assert!(
            !self
                .heap
                .iter()
                .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell))
        );
        // assert!(
        //     self.heap == heap,
        //     "{} {} {}",
        //     heap.len(),
        //     self.h,
        //     self.heap.len()
        // );
        ctlf
    }

    #[allow(dead_code)]
    // ()
    pub(crate) fn post_order_walk<F>(
        &mut self,
        a0: Addr,
        mut f: F,
    ) -> ControlFlow<(), ()>
    where
        F: FnMut(Either<Addr, (con::Con, usize)>) -> ControlFlow<(), ()>,
    {
        use core::cmp;

        let a0 = self.deref(a0);
        {
            let cell = *self.store(a0);
            match cell.tag() {
                cell::Ref => {
                    let a = unsafe { addr::from_raw(cell.value()) };
                    return f(Either::Left(a));
                }
                cell::Con => {
                    let arity = 0;
                    let c = unsafe { con::from_raw(cell.value()) };
                    return f(Either::Right((c, arity)));
                }
                cell::Lis | cell::Str => (),
            }
        }
        // assert!(self.h == self.heap.len());
        let h = self.heap.len();
        let mut ctlf = ControlFlow::Continue(());
        // Functor arity.
        fn adicity(cell: Cell) -> usize {
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            match c.tag() {
                con::Flt | con::Int => 0,
                con::Atom => {
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    *pi.arity() as usize
                }
            }
        }
        // post-order walk from left to right
        {
            // debug_assert!(!self.heap.iter().any(cell::is_flagged));
            fn mark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            // unmark(&mut heap[root]);
            let (mut prev, mut curr, mut next) =
                (None, root, cell::hget(&heap[root]));
            // Marking Phase.
            'outer: loop {
                // Ascent
                'ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            if curr == i {
                                break 'ascent;
                            }
                            let hold = cell::hput(&mut heap[i], curr);
                            prev = Some(curr);
                            curr = i;
                            next = hold;
                            // continue 'ascent
                        }
                        cell::Con => break 'ascent,
                        cell::Lis => {
                            let i = next.unwrap();
                            let arity = 2;
                            let len = cmp::min(heap[..root][i..].len(), arity);
                            // if heap[i..][..len].iter().all(|cell| {
                            //     cell::is_flagged(cell) || is_marked(cell)
                            // }) {
                            //     break 'ascent;
                            // }
                            match heap[i..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    if j == 0 {
                                        mark(&mut heap[curr]);
                                    }
                                    let k = i + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => break 'ascent,
                            }
                            // continue 'ascent
                        }
                        cell::Str => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            cell::flag(&mut heap[i]);
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            match heap[i + 1..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    let k = i + 1 + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => {
                                    // cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    break 'ascent;
                                }
                            }
                            // continue 'ascent
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    if ctlf.is_continue() {
                        let cell = heap[curr];
                        match cell.tag() {
                            cell::Ref => {
                                let i = next.unwrap();
                                if curr == i {
                                    let a = addr::heap(i);
                                    ctlf = f(Either::Left(a));
                                }
                            }
                            cell::Con => {
                                debug_assert_eq!(adicity(cell), 0);
                                let arity = 0;
                                let c = unsafe { con::from_raw(cell.value()) };
                                ctlf = f(Either::Right((c, arity)));
                            }
                            cell::Lis => {
                                let dot = con::Atom::try_from(".").unwrap();
                                {
                                    let c = con::from_atom(dot);
                                    let arity = 2;
                                    ctlf = f(Either::Right((c, arity)));
                                }
                            }
                            cell::Str => {
                                let i = next.unwrap();
                                let cell = heap[i];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = unsafe { con::from_raw(cell.value()) };
                                debug_assert_eq!(c.tag(), con::Atom);
                                let pi =
                                    unsafe { con::pi::from_raw(c.value()) };
                                {
                                    let c = con::from_atom(pi.name());
                                    let arity = *pi.arity() as usize;
                                    ctlf = f(Either::Right((c, arity)));
                                }
                            }
                        }
                    }
                    if curr == root {
                        break 'outer;
                    }
                    let Some(p) = prev else { unreachable!() };
                    let cell = heap[p];
                    match cell.tag() {
                        cell::Ref => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Con => unreachable!(),
                        cell::Lis => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            if is_marked(&heap[p]) {
                                unmark(&mut heap[p]);
                                curr += 1;
                                if ctlf.is_continue()
                                    && curr < root
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    let k = curr;
                                    curr = p;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                            }
                            curr -= 1;
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Str => {
                            let (i, arity) = heap[..curr]
                                .iter()
                                .enumerate()
                                .rev()
                                .find_map(|(i, &cell)| match cell.tag() {
                                    cell::Con => {
                                        let arity = adicity(cell);
                                        if arity > 0 {
                                            Some((i, arity))
                                        } else {
                                            None
                                        }
                                    }
                                    _ => None,
                                })
                                .unwrap();
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            let s = curr - (i + 1) + 1;
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            curr = p;
                            match heap[i + 1..][..len].iter().skip(s).position(
                                |cell| {
                                    ctlf.is_continue()
                                        && !cell::is_flagged(cell)
                                        && !is_marked(cell)
                                },
                            ) {
                                Some(j) => {
                                    let k = i + 1 + s + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                                None => {
                                    // cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    // Descent
                                    next = Some(i);
                                    curr = p;
                                    prev = cell::hget(&heap[curr]); /* leap of faith */
                                    // if hold != next {
                                    //     prev = hold;
                                    // } else {
                                    //     prev = None;
                                    // }
                                }
                            }
                            // continue 'descent
                        }
                    }
                }
            }
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            heap.truncate(h);
            debug_assert!(!heap.iter().any(cell::is_flagged));
        }
        debug_assert!(
            !self
                .heap
                .iter()
                .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell))
        );
        // assert!(
        //     self.heap == heap,
        //     "{} {} {}",
        //     heap.len(),
        //     self.h,
        //     self.heap.len()
        // );
        ctlf
    }

    #[allow(dead_code)]
    // ()
    pub(crate) fn post_order_path<F>(
        &mut self,
        a0: Addr,
        mut f: F,
    ) -> ControlFlow<(), ()>
    where
        F: FnMut(Either<Addr, (con::Con, usize)>) -> ControlFlow<(), ()>,
    {
        use core::cmp;

        let a0 = self.deref(a0);
        {
            let cell = *self.store(a0);
            match cell.tag() {
                cell::Ref => {
                    let a = unsafe { addr::from_raw(cell.value()) };
                    return f(Either::Left(a));
                }
                cell::Con => {
                    let arity = 0;
                    let c = unsafe { con::from_raw(cell.value()) };
                    return f(Either::Right((c, arity)));
                }
                cell::Lis | cell::Str => (),
            }
        }
        // assert!(self.h == self.heap.len());
        let h = self.heap.len();
        let mut ctlf = ControlFlow::Continue(());
        // Functor arity.
        fn adicity(cell: Cell) -> usize {
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            match c.tag() {
                con::Flt | con::Int => 0,
                con::Atom => {
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    *pi.arity() as usize
                }
            }
        }
        // post-order coloring from left to right
        {
            // debug_assert!(!self.heap.iter().any(cell::is_flagged));
            fn mark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            unmark(&mut heap[root]);
            let (mut prev, mut curr, mut next) =
                (None, root, cell::hget(&heap[root]));
            // Marking Phase.
            'outer: loop {
                // Ascent
                'ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            if curr == i {
                                break 'ascent;
                            }
                            let hold = cell::hput(&mut heap[i], curr);
                            prev = Some(curr);
                            curr = i;
                            next = hold;
                            // continue 'ascent
                        }
                        cell::Con => break 'ascent,
                        cell::Lis => {
                            let i = next.unwrap();
                            let arity = 2;
                            let len = cmp::min(heap[..root][i..].len(), arity);
                            // if heap[i..][..len].iter().all(|cell| {
                            //     cell::is_flagged(cell) || is_marked(cell)
                            // }) {
                            //     break 'ascent;
                            // }
                            match heap[i..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    if j == 0 {
                                        mark(&mut heap[curr]);
                                    }
                                    let k = i + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => break 'ascent,
                            }
                            // continue 'ascent
                        }
                        cell::Str => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            cell::flag(&mut heap[i]);
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            match heap[i + 1..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    let k = i + 1 + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => {
                                    // cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    // mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    break 'ascent;
                                }
                            }
                            // continue 'ascent
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    if ctlf.is_continue() && !is_marked(&heap[curr]) {
                        let cell = heap[curr];
                        match cell.tag() {
                            cell::Ref => {
                                let i = next.unwrap();
                                if curr == i {
                                    let a = addr::heap(i);
                                    ctlf = f(Either::Left(a));
                                }
                            }
                            cell::Con => {
                                debug_assert_eq!(adicity(cell), 0);
                                let arity = 0;
                                let c = unsafe { con::from_raw(cell.value()) };
                                ctlf = f(Either::Right((c, arity)));
                            }
                            cell::Lis => {
                                let dot = con::Atom::try_from(".").unwrap();
                                {
                                    let c = con::from_atom(dot);
                                    let arity = 2;
                                    ctlf = f(Either::Right((c, arity)));
                                }
                            }
                            cell::Str => {
                                let i = next.unwrap();
                                let cell = heap[i];
                                debug_assert_eq!(cell.tag(), cell::Con);
                                let c = unsafe { con::from_raw(cell.value()) };
                                debug_assert_eq!(c.tag(), con::Atom);
                                let pi =
                                    unsafe { con::pi::from_raw(c.value()) };
                                {
                                    let c = con::from_atom(pi.name());
                                    let arity = *pi.arity() as usize;
                                    ctlf = f(Either::Right((c, arity)));
                                }
                            }
                        }
                    }
                    mark(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    let Some(p) = prev else { unreachable!() };
                    let cell = heap[p];
                    match cell.tag() {
                        cell::Ref => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Con => unreachable!(),
                        cell::Lis => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            if is_marked(&heap[p]) {
                                unmark(&mut heap[p]);
                                curr += 1;
                                if ctlf.is_continue()
                                    && curr < root
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    let k = curr;
                                    curr = p;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                            }
                            curr -= 1;
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Str => {
                            let (i, arity) = heap[..curr]
                                .iter()
                                .enumerate()
                                .rev()
                                .find_map(|(i, &cell)| match cell.tag() {
                                    cell::Con => {
                                        let arity = adicity(cell);
                                        if arity > 0 {
                                            Some((i, arity))
                                        } else {
                                            None
                                        }
                                    }
                                    _ => None,
                                })
                                .unwrap();
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            let s = curr - (i + 1) + 1;
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            curr = p;
                            match heap[i + 1..][..len].iter().skip(s).position(
                                |cell| {
                                    ctlf.is_continue()
                                        && !cell::is_flagged(cell)
                                        && !is_marked(cell)
                                },
                            ) {
                                Some(j) => {
                                    let k = i + 1 + s + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                                None => {
                                    // cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    // mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    // Descent
                                    next = Some(i);
                                    curr = p;
                                    prev = cell::hget(&heap[curr]); /* leap of faith */
                                    // if hold != next {
                                    //     prev = hold;
                                    // } else {
                                    //     prev = None;
                                    // }
                                }
                            }
                            // continue 'descent
                        }
                    }
                }
            }
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            heap.truncate(h);
            debug_assert!(!heap.iter().any(cell::is_flagged));
        }
        {
            // debug_assert!(!self.heap.iter().any(cell::is_flagged));
            fn mark(cell: &mut Cell) {
                cell::unmark(cell)
            }
            fn unmark(cell: &mut Cell) {
                cell::mark(cell)
            }
            fn is_marked(cell: &Cell) -> bool {
                !cell::is_marked(cell)
            }
            // Initial Phase.
            let cell = *self.store(a0);
            let heap = &mut self.heap;
            let root = heap.len();
            heap.push(cell);
            unmark(&mut heap[root]);
            let (mut prev, mut curr, mut next) =
                (None, root, cell::hget(&heap[root]));
            // Marking Phase.
            'outer: loop {
                // Ascent
                'ascent: while !cell::is_flagged(&heap[curr]) {
                    cell::flag(&mut heap[curr]);
                    let cell = heap[curr];
                    match cell.tag() {
                        cell::Ref => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            if curr == i {
                                break 'ascent;
                            }
                            let hold = cell::hput(&mut heap[i], curr);
                            prev = Some(curr);
                            curr = i;
                            next = hold;
                            // continue 'ascent
                        }
                        cell::Con => break 'ascent,
                        cell::Lis => {
                            let i = next.unwrap();
                            let arity = 2;
                            let len = cmp::min(heap[..root][i..].len(), arity);
                            // if heap[i..][..len].iter().all(|cell| {
                            //     cell::is_flagged(cell) || is_marked(cell)
                            // }) {
                            //     break 'ascent;
                            // }
                            match heap[i..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    if j == 0 {
                                        mark(&mut heap[curr]);
                                    }
                                    let k = i + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => break 'ascent,
                            }
                            // continue 'ascent
                        }
                        cell::Str => {
                            let i = next.unwrap();
                            if cell::is_flagged(&heap[i]) {
                                break 'ascent;
                            }
                            if is_marked(&heap[i]) {
                                break 'ascent;
                            }
                            cell::flag(&mut heap[i]);
                            let cell = heap[i];
                            debug_assert_eq!(cell.tag(), cell::Con);
                            let c = unsafe { con::from_raw(cell.value()) };
                            debug_assert_eq!(c.tag(), con::Atom);
                            let pi = unsafe { con::pi::from_raw(c.value()) };
                            let arity = *pi.arity() as usize;
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            match heap[i + 1..][..len].iter().position(|cell| {
                                !cell::is_flagged(cell) && !is_marked(cell)
                            }) {
                                Some(j) => {
                                    let k = i + 1 + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                }
                                None => {
                                    // cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    // mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    break 'ascent;
                                }
                            }
                            // continue 'ascent
                        }
                    }
                }
                // Descent
                'descent: while cell::is_flagged(&heap[curr]) {
                    cell::unflag(&mut heap[curr]);
                    mark(&mut heap[curr]);
                    if curr == root {
                        break 'outer;
                    }
                    let Some(p) = prev else { unreachable!() };
                    let cell = heap[p];
                    match cell.tag() {
                        cell::Ref => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Con => unreachable!(),
                        cell::Lis => {
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            if is_marked(&heap[p]) {
                                unmark(&mut heap[p]);
                                curr += 1;
                                if true /* ctlf */
                                    && curr < root
                                    && !cell::is_flagged(&heap[curr])
                                    && !is_marked(&heap[curr])
                                {
                                    let k = curr;
                                    curr = p;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                            }
                            curr -= 1;
                            // Descent
                            next = Some(curr);
                            curr = p;
                            prev = cell::hget(&heap[curr]); /* leap of faith */
                            // if hold != next {
                            //     prev = hold;
                            // } else {
                            //     prev = None;
                            // }
                            // continue 'descent
                        }
                        cell::Str => {
                            let (i, arity) = heap[..curr]
                                .iter()
                                .enumerate()
                                .rev()
                                .find_map(|(i, &cell)| match cell.tag() {
                                    cell::Con => {
                                        let arity = adicity(cell);
                                        if arity > 0 {
                                            Some((i, arity))
                                        } else {
                                            None
                                        }
                                    }
                                    _ => None,
                                })
                                .unwrap();
                            let len =
                                cmp::min(heap[..root][i + 1..].len(), arity);
                            let s = curr - (i + 1) + 1;
                            if let Some(i) = next {
                                cell::hput(&mut heap[curr], i);
                            }
                            curr = p;
                            match heap[i + 1..][..len].iter().skip(s).position(
                                |cell| {
                                    true /* ctlf */
                                        && !cell::is_flagged(cell)
                                        && !is_marked(cell)
                                },
                            ) {
                                Some(j) => {
                                    let k = i + 1 + s + j;
                                    // Ascent
                                    let hold = cell::hput(&mut heap[k], curr);
                                    prev = Some(curr);
                                    curr = k;
                                    next = hold;
                                    break 'descent;
                                }
                                None => {
                                    // cell::unflag(&mut heap[i - 1]);
                                    cell::unflag(&mut heap[i]);
                                    // mark(&mut heap[i - 1]);
                                    mark(&mut heap[i]);
                                    // Descent
                                    next = Some(i);
                                    curr = p;
                                    prev = cell::hget(&heap[curr]); /* leap of faith */
                                    // if hold != next {
                                    //     prev = hold;
                                    // } else {
                                    //     prev = None;
                                    // }
                                }
                            }
                            // continue 'descent
                        }
                    }
                }
            }
            debug_assert_eq!(heap[root].tag(), cell.tag());
            debug_assert_eq!(heap[root].value(), cell.value());
            heap.truncate(h);
            debug_assert!(!heap.iter().any(cell::is_flagged));
        }
        debug_assert!(
            !self
                .heap
                .iter()
                .any(|cell| cell::is_flagged(cell) || cell::is_marked(cell))
        );
        // assert!(
        //     self.heap == heap,
        //     "{} {} {}",
        //     heap.len(),
        //     self.h,
        //     self.heap.len()
        // );
        ctlf
    }
}
