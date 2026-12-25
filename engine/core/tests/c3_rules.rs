//! The C3 tree rules of Core p.198-199 on bare data: every legal shape passes, every illegal one is refused (the owner, 2026-12-09:
//! "ensure that every possible legal configuration works, and filter out illegal configurations").
//! Shapes: (is_master, computers, parent) per unit.
use btsim_core::c3::illegal_links;

fn run(spec: &[(bool, u32, Option<usize>)]) -> Vec<usize> {
    let is_master: Vec<bool> = spec.iter().map(|s| s.0).collect();
    let comp: Vec<u32> = spec.iter().map(|s| s.1).collect();
    let mut parent: Vec<Option<usize>> = spec.iter().map(|s| s.2).collect();
    illegal_links(&is_master, &comp, &mut parent).into_iter().map(|x| x.0).collect()
}
const M: (bool, u32) = (true, 1);
const MM: (bool, u32) = (true, 2);
const S: (bool, u32) = (false, 0);
fn n(k: (bool, u32), p: Option<usize>) -> (bool, u32, Option<usize>) {
    (k.0, k.1, p)
}

#[test]
fn legal_networks_pass() {
    // a lance: one Master, three Slaves
    assert!(run(&[n(M, None), n(S, Some(0)), n(S, Some(0)), n(S, Some(0))]).is_empty());
    // one Master, one Slave
    assert!(run(&[n(M, None), n(S, Some(0))]).is_empty());
    // a lance of four Masters (every Slave replaced by a Master)
    assert!(run(&[n(M, None), n(M, Some(0)), n(M, Some(0)), n(M, Some(0))]).is_empty());
    // a company, configuration 1: a company Master over three lance Masters, each with three Slaves (it carries two computers: 12 units)
    let mut c1 = vec![n(MM, None), n(M, Some(0)), n(M, Some(0))];
    for l in [0usize, 1, 2] {
        for _ in 0..3 {
            c1.push(n(S, Some(l)));
        }
    }
    assert_eq!(c1.len(), 12);
    // the MM unit (0) is the company Master over 1, 2 and its own lance (Slaves of 0): Masters 1, 2 and three own Slaves + their Slaves
    for (i, u) in c1.iter_mut().enumerate().skip(3) {
        let lance = (i - 3) / 3;
        u.2 = Some(lance);
    }
    assert!(run(&c1).is_empty(), "company, configuration 2");
    // an all-Master lance under a company (the lance Master 1 controls three Masters) - the rulebook's own example
    let mut c = vec![n(MM, None), n(M, Some(0)), n(M, Some(0))];
    for _ in 0..3 {
        c.push(n(M, Some(1)));
    }
    for _ in 0..3 {
        c.push(n(S, Some(2)));
    }
    assert!(run(&c).is_empty(), "an all-Master lance under a company Master");
    // two Masters with a Master each and Slaves elsewhere: Slaves and Masters under different parents
    assert!(run(&[n(M, None), n(M, Some(0)), n(S, Some(1)), n(S, Some(1)), n(S, Some(1)), n(M, Some(0)), n(S, Some(5))]).is_empty());
}

#[test]
fn illegal_networks_are_refused() {
    // a fourth Slave
    assert_eq!(run(&[n(M, None), n(S, Some(0)), n(S, Some(0)), n(S, Some(0)), n(S, Some(0))]), vec![4]);
    // a Master with Masters and a Slave together (one computer)
    assert_eq!(run(&[n(M, None), n(M, Some(0)), n(S, Some(0))]), vec![2]);
    // linked to a Slave
    assert_eq!(run(&[n(S, None), n(S, Some(0))]), vec![1]);
    // three levels with units of their own: company Master, lance Master, a Master that has a Slave
    assert_eq!(run(&[n(M, None), n(M, Some(0)), n(M, Some(1)), n(S, Some(2))]), vec![2]);
    // a Master under an all-Master lance (a fourth level)
    assert!(!run(&[n(M, None), n(M, Some(0)), n(M, Some(1)), n(M, Some(2))]).is_empty());
    // a loop
    assert!(!run(&[n(M, Some(1)), n(M, Some(0))]).is_empty());
    // thirteen units: a company Master with one computer, three lance Masters, nine Slaves
    let mut c = vec![n(M, None), n(M, Some(0)), n(M, Some(0)), n(M, Some(0))];
    for l in [1usize, 2, 3] {
        for _ in 0..3 {
            c.push(n(S, Some(l)));
        }
    }
    assert_eq!(c.len(), 13);
    assert_eq!(run(&c), vec![12]);
}

#[test]
fn each_spare_master_computer_runs_one_more_lance() {
    const M3: (bool, u32) = (true, 3);
    // three computers: the company, plus two lances of its own = six Slaves
    let mut six = vec![n(M3, None)];
    for _ in 0..6 {
        six.push(n(S, Some(0)));
    }
    assert!(run(&six).is_empty(), "three computers, six Slaves");
    six.push(n(S, Some(0)));
    assert_eq!(run(&six), vec![7], "a seventh Slave has no lance to join");
    // two computers hold only one lance of Slaves
    assert_eq!(run(&[n(MM, None), n(S, Some(0)), n(S, Some(0)), n(S, Some(0)), n(S, Some(0))]), vec![4]);
}
