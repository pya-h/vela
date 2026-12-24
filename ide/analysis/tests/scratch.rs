#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::panic)]
use vela_analysis::Analysis;

const SOURCE: &str = "\
task f(safe& x: int, safe fixed& t: [text: float]@r, safe bind& m: [:int]@r)
    <- x
fi
task g()
    safe region r default
    safe flex hits: int = 0
    safe bind items = new [safe Account]() at r
    safe hold snap = 1
fi
shape Account
    id: int
    shared safe flex total: int = 0
    shared safe read version: int = 1
fi
";

#[test]
fn dump() {
    let a = Analysis::new(SOURCE);
    println!("DIAGS");
    for d in a.diagnostics() {
        println!("  {:?}", d);
    }
    println!("OUTLINE");
    for o in a.outline() {
        println!("  {:?} {:?} {:?}", o.name, o.kind, o.detail);
    }
    println!("HOVER");
    for needle in [
        "safe", "total", "version", "hits", "items", "snap", "x", "t", "m", "r",
        "Account", "int",
    ] {
        let byte = SOURCE.find(needle).unwrap_or_else(|| panic!("no {:?}", needle));
        match a.hover(byte) {
            Some(h) => println!("  hover {:?}: code={:?} doc={:?}", needle, h.code, h.doc),
            None => println!("  hover {:?}: none", needle),
        }
    }
}
