av::scope! {
    proof = [bounds = "Open."],
    goals = [bounds = r#"Keep "\n" literal."#],
    scope = [target = "first\nsecond", domain = "bytes"],
    surfaces = [], assumptions = [], audit = [], findings = [], evidence = [],
    verdict = [status = "Pending."],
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
