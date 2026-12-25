#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::panic)]

use vela_analysis::Analysis;

const SOURCE: &str = "\
shape Account
    id: int
    shared safe flex total: int = 0
    shared safe read version: int = 1
    priv shared safe bind last: int = 0
fi

task bump(safe& x: int, safe fixed& t: [text: float]@r, safe bind& m: [:int]@r) -> bool ~ LockError
    &[flex& dst = &x] {
        dst++
    }
    <- true
fi

task demo()
    safe region r default
    safe flex hits: int = 0
    safe bind items = new [safe int]() at r
    safe hold snap = 1
    &{
        hits++
    }
    fixed err: LockError = LockError.TimedOut
    match err
    case TimedOut
    case Cancelled
    case Poisoned
    fi
fi
";

#[test]
fn safeblock_hover_and_classification() {
    let a = Analysis::new(SOURCE);

    let hover_at = |needle: &str| {
        let byte = SOURCE.find(needle).unwrap_or_else(|| panic!("missing {:?}", needle));
        a.hover(byte).unwrap_or_else(|| panic!("no hover for {:?}", needle))
    };

    assert!(hover_at("total").code.contains("shared safe flex total"));
    assert!(hover_at("version").code.contains("shared safe read version"));
    assert!(hover_at("last").code.contains("priv shared safe bind last"));
    assert!(hover_at("Account").code.contains("shared safe flex total"));
    assert!(hover_at("Account").code.contains("shared safe read version"));

    let safe_param = SOURCE.find("x: int").unwrap();
    assert!(a.hover(safe_param).unwrap().code.starts_with("safe& x:"));
    let fixed_param = SOURCE.find("t: [text").unwrap();
    assert!(a.hover(fixed_param).unwrap().code.starts_with("safe fixed& t:"));
    let bind_param = SOURCE.find("m: [:int]").unwrap();
    assert!(a.hover(bind_param).unwrap().code.starts_with("safe bind& m:"));

    let reg = SOURCE.find("r default").unwrap();
    assert_eq!(a.hover(reg).unwrap().code, "safe region r");

    assert!(hover_at("hits").code.starts_with("safe flex hits:"));
    assert!(hover_at("items").code.starts_with("safe bind items"));
    assert!(hover_at("snap").code.starts_with("safe hold snap"));

    let lock_err = SOURCE.find("LockError").unwrap();
    assert!(a.hover(lock_err).unwrap().code.contains("kind LockError"));
    let timed_out = SOURCE.find("TimedOut").unwrap();
    assert_eq!(a.hover(timed_out).unwrap().code, "TimedOut");
    assert_eq!(hover_at("Cancelled").code, "Cancelled");
    assert_eq!(hover_at("Poisoned").code, "Poisoned");
}

#[test]
fn safeblock_completions() {
    let shape_src = "shape S\n    shared ";
    let shape_labels: Vec<String> = Analysis::new(shape_src)
        .complete(shape_src.len())
        .items
        .into_iter()
        .map(|i| i.label)
        .collect();
    assert!(shape_labels.contains(&"safe".to_string()), "got {:?}", shape_labels);

    let safe_stmt = "task main()\n    safe ";
    let safe_labels: Vec<String> = Analysis::new(safe_stmt)
        .complete(safe_stmt.len())
        .items
        .into_iter()
        .map(|i| i.label)
        .collect();
    for want in ["flex", "bind", "hold", "region"] {
        assert!(safe_labels.contains(&want.to_string()), "missing {} in {:?}", want, safe_labels);
    }

    let param_src = "task f(";
    let param_labels: Vec<String> = Analysis::new(param_src)
        .complete(param_src.len())
        .items
        .into_iter()
        .map(|i| i.label)
        .collect();
    for want in ["safe&", "safe fixed&", "safe bind&"] {
        assert!(param_labels.contains(&want.to_string()), "missing {} in {:?}", want, param_labels);
    }

    let err_src = "task f() -> int ~ ";
    let err_labels: Vec<String> = Analysis::new(err_src)
        .complete(err_src.len())
        .items
        .into_iter()
        .map(|i| i.label)
        .collect();
    assert!(err_labels.contains(&"LockError".to_string()), "got {:?}", err_labels);

    let var_src = "task f() -> LockError\n    <- LockError.";
    let var_labels: Vec<String> = Analysis::new(var_src)
        .complete(var_src.len())
        .items
        .into_iter()
        .map(|i| i.label)
        .collect();
    for want in ["TimedOut", "Cancelled", "Poisoned"] {
        assert!(var_labels.contains(&want.to_string()), "missing {} in {:?}", want, var_labels);
    }

    let shared_safe = "shape S\n    shared safe ";
    let shared_safe_labels: Vec<String> = Analysis::new(shared_safe)
        .complete(shared_safe.len())
        .items
        .into_iter()
        .map(|i| i.label)
        .collect();
    for want in ["flex", "bind", "read"] {
        assert!(
            shared_safe_labels.contains(&want.to_string()),
            "missing {} in {:?}",
            want,
            shared_safe_labels
        );
    }
    assert!(!shared_safe_labels.contains(&"hold".to_string()));
    assert!(!shared_safe_labels.contains(&"region".to_string()));

    let safe_param = "task f(safe ";
    let safe_param_labels: Vec<String> = Analysis::new(safe_param)
        .complete(safe_param.len())
        .items
        .into_iter()
        .map(|i| i.label)
        .collect();
    for want in ["fixed&", "bind&"] {
        assert!(
            safe_param_labels.contains(&want.to_string()),
            "missing {} in {:?}",
            want,
            safe_param_labels
        );
    }

    let safe_elem = "task f(xs: [safe ";
    let safe_elem_labels: Vec<String> = Analysis::new(safe_elem)
        .complete(safe_elem.len())
        .items
        .into_iter()
        .map(|i| i.label)
        .collect();
    assert!(
        !safe_elem_labels.contains(&"hold".to_string()),
        "got {:?}",
        safe_elem_labels
    );
    assert!(
        !safe_elem_labels.contains(&"region".to_string()),
        "got {:?}",
        safe_elem_labels
    );
}

#[test]
fn safeblock_alias_scoping_and_shorthand() {
    let alias_src = "\
task f(safe& x: int)
    &[flex& dst = &x] {
        dst++
    }
    &[flex& x, after 25] {
        x++
    }
fi
";
    let a = Analysis::new(alias_src);
    let dst_use = alias_src.find("dst++").unwrap();
    let dst_hover = a.hover(dst_use).unwrap();
    assert!(
        dst_hover.code.contains("int"),
        "expected int hover for alias dst, got {:?}",
        dst_hover
    );
    let x_short = alias_src.find("flex& x, after").unwrap() + "flex& ".len();
    let x_hover = a.hover(x_short).unwrap();
    assert!(
        x_hover.code.contains("safe& x"),
        "expected safe& x hover for shorthand target, got {:?}",
        x_hover
    );

    let multiline = "\
task f(safe& x: int)
    &{
        after 50
        x++
    } { failure err
        match err
        case TimedOut
        case Cancelled
        case Poisoned
        fi
    }
fi
";
    let m = Analysis::new(multiline);
    let after_pos = multiline.find("after 50").unwrap();
    let after_tok = m
        .tokens()
        .into_iter()
        .find(|t| t.from == after_pos)
        .unwrap();
    assert_eq!(after_tok.class, vela_analysis::TokenClass::Keyword);
}

#[test]
fn safeblock_handles_every_prefix_without_panic() {
    for (end, _) in SOURCE.char_indices() {
        let prefix = &SOURCE[..end];
        let a = Analysis::new(prefix);
        let _ = a.tokens();
        let _ = a.outline();
        let _ = a.diagnostics();
        let _ = a.hover(end);
        let _ = a.complete(end);
    }
}
