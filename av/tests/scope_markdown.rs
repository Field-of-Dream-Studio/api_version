av::scope! {
    proof = [bounds = "Open."],
    goals = [bounds = r#"Keep "\n" literal."#],
    scope = [target = "first\nsecond", domain = "bytes"],
    surfaces = [], assumptions = [], audit = [], findings = [], evidence = [],
    verdict = [status = "Pending."],
}

#[test]
fn claims_preserve_section_order_labels_and_literal_values() {
    use av::{ClaimLabel, ClaimSection};

    let entries = |section: &av::Claim| match section.content {
        ClaimSection::Children(entries) => entries,
        ClaimSection::Text(_) => panic!("expected a section"),
    };
    let claims: av::Claims = CLAIMS;
    assert_eq!(claims.len(), 9);
    assert_eq!(claims[1].label, ClaimLabel("goals"));
    assert_eq!(claims[1].title, "Security Goals");
    assert_eq!(claims[4].label, ClaimLabel("proof"));
    let goal = entries(&claims[1])[0];
    let proof = entries(&claims[4])[0];
    assert_eq!(goal.label, ClaimLabel("bounds"));
    assert_eq!(proof.label, goal.label);
    assert_eq!(goal.content, ClaimSection::Text(r#"Keep "\n" literal."#));
    assert_eq!(proof.content, ClaimSection::Text("Open."));
    let scope = entries(&claims[0]);
    assert_eq!(scope[0].content, ClaimSection::Text("first\nsecond"));
    assert_eq!(scope[1].label, ClaimLabel("domain"));
    assert!(entries(&claims[2]).is_empty());
}

#[test]
fn raw_labels_match_plain_names_without_changing_the_title() {
    av::scope! {
        scope = [], goals = [r#bounds = "In bounds."], surfaces = [],
        assumptions = [], proof = [bounds = "Open."], audit = [],
        findings = [], evidence = [], verdict = [],
    }
    let av::ClaimSection::Children(goals) = CLAIMS[1].content else {
        panic!("expected goals");
    };
    assert_eq!(goals[0].label, av::ClaimLabel("bounds"));
    assert_eq!(goals[0].title, "r#bounds");
    assert!(MARKDOWN.contains("**r#bounds**"));
}

#[test]
fn markdown_follows_section_order_and_preserves_literal_values() {
    assert_eq!(
        MARKDOWN,
        concat!(
            "## 1. Scope\n\n- **target** first\nsecond\n- **domain** bytes\n\n",
            "## 2. Security Goals\n\n- **bounds** Keep \"\\n\" literal.\n\n",
            "## 3. Attack Surface Model\n\n\n",
            "## 4. Assumptions\n\n\n",
            "## 5. Proof\n\n- **bounds** Open.\n\n",
            "## 6. Audit-Side Checks\n\n\n",
            "## 7. Unsafe Findings\n\n\n",
            "## 8. Required Evidence\n\n\n",
            "## 9. Final Verdict\n\n- **status** Pending.\n\n",
        )
    );
}
