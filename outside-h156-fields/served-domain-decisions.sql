SELECT o.object_id,o.object_kind,o.domain_id,o.source_kind,o.source_id,
                    o.source_revision,o.created_commit_seq,NULL AS invalidated_commit_seq,
                    NULL AS superseded_by,o.sensitivity_class,
                    d.maturity AS d_maturity,
                    d.effective_maturity AS d_effective_maturity,
                    d.disposition AS d_disposition,d.visibility AS d_visibility,
                    d.taint_class AS d_taint_class,d.source_class AS d_source_class,
                    d.policy_revision AS d_policy_revision,
                    d.sensitivity_class AS d_sensitivity_class,
                    d.approval_object_id AS d_approval_object_id,
                    s.maturity AS s_maturity,
                    s.effective_maturity AS s_effective_maturity,
                    s.disposition AS s_disposition,s.visibility AS s_visibility,
                    s.taint_class AS s_taint_class,s.source_class AS s_source_class,
                    s.policy_revision AS s_policy_revision,
                    s.sensitivity_class AS s_sensitivity_class,
                    s.approval_object_id AS s_approval_object_id,
                    CASE WHEN o.object_kind='decision'
                          AND dec.decision_kind='adr_accepted'
                          AND dec.created_commit_seq<=:governing_as_of
                          AND (dec.invalidated_commit_seq IS NULL
                               OR :governing_as_of<dec.invalidated_commit_seq)
                         THEN 1 ELSE 0 END AS accepted_decision,
                    CASE WHEN lh.admission_decision_id IS NULL THEN NULL
                         ELSE MAX(CASE CASE lh.taint_class WHEN 'user_explicit' THEN 'normal' WHEN 'user_inferred' THEN 'normal' WHEN 'current_code' THEN 'normal' WHEN 'current_test' THEN 'normal' WHEN 'current_config' THEN 'normal' WHEN 'repo_untrusted_text' THEN 'normal' WHEN 'tool_untrusted_output' THEN 'normal' WHEN 'assistant_inference' THEN 'normal' WHEN 'memory_classifier_inference' THEN 'normal' WHEN 'personal' THEN 'sensitive' WHEN 'unclassifiable' THEN 'sensitive' ELSE 'secret' END WHEN 'normal' THEN 0 WHEN 'sensitive' THEN 1 ELSE 2 END,CASE lh.sensitivity_class WHEN 'normal' THEN 0 WHEN 'sensitive' THEN 1 ELSE 2 END) END AS lineage_history_rank,
                    d.commit_seq AS d_commit_seq,
                    dec.scope_id AS scope_id,
                    ev.sensitivity_class AS evidence_sensitivity_class,
                    CASE WHEN dec.evidence_id IS NULL THEN NULL
                         ELSE (SELECT cited.sensitivity_class FROM evidence_meta cited
                                WHERE cited.evidence_id=dec.evidence_id)
                         END AS cited_evidence_sensitivity_class,
                    sup.sensitivity_class AS support_evidence_sensitivity_class,
                    CASE WHEN d.trigger_object_id IS NULL THEN NULL
                         ELSE (SELECT t.sensitivity_class FROM observations t
                                WHERE t.object_id=d.trigger_object_id) END AS d_trigger_sensitivity_class,
                    CASE WHEN d.trigger_object_id IS NULL THEN NULL
                         ELSE (SELECT e.sensitivity_class FROM observations t
                                JOIN evidence_meta e ON e.evidence_id=t.evidence_id
                                WHERE t.object_id=d.trigger_object_id) END AS d_trigger_evidence_sensitivity_class,
                    CASE WHEN s.trigger_object_id IS NULL THEN NULL
                         ELSE (SELECT t.sensitivity_class FROM observations t
                                WHERE t.object_id=s.trigger_object_id) END AS s_trigger_sensitivity_class,
                    CASE WHEN s.trigger_object_id IS NULL THEN NULL
                         ELSE (SELECT e.sensitivity_class FROM observations t
                                JOIN evidence_meta e ON e.evidence_id=t.evidence_id
                                WHERE t.object_id=s.trigger_object_id) END AS s_trigger_evidence_sensitivity_class,
                    d.admission_decision_id AS d_admission_decision_id,
                    o.rowid AS o_rowid
             FROM object_registry o
             LEFT JOIN decisions dec ON dec.object_id=o.object_id
             LEFT JOIN evidence_meta ev ON ev.object_id=o.object_id
             LEFT JOIN evidence_meta sup ON sup.evidence_id=CASE WHEN dec.decision_id IS NULL
                OR NOT EXISTS(SELECT 1 FROM decision_events ae
                              WHERE ae.commit_seq<=:governing_as_of) THEN NULL
              ELSE (SELECT se.evidence_id FROM decision_events de
                    JOIN evidence_meta se ON se.evidence_id=de.evidence_id
                    WHERE de.decision_id=dec.decision_id
                      AND de.event_kind='memory_reviewer_support'
                      AND de.commit_seq<=:governing_as_of
                    ORDER BY CASE se.sensitivity_class WHEN 'normal' THEN 0 WHEN 'sensitive' THEN 1 ELSE 2 END DESC
                    LIMIT 1) END
             LEFT JOIN admission_decisions s
               ON s.admission_decision_id=CASE WHEN EXISTS(
                    SELECT 1 FROM admission_decisions l
                    WHERE l.subject_object_id IS NULL
                      AND l.commit_seq IS NOT NULL
                      AND l.commit_seq<=:governing_as_of) THEN (
    SELECT a.admission_decision_id
    FROM admission_decisions a
    WHERE a.subject_object_id IS NULL
      AND a.source_kind=o.source_kind
      AND a.source_id=o.source_id
      AND a.source_revision=o.source_revision
      AND a.commit_seq IS NOT NULL
      AND a.commit_seq<=:governing_as_of
    ORDER BY a.commit_seq DESC,a.admission_decision_id DESC
    LIMIT 1
) END
             LEFT JOIN admission_decisions lh
               ON lh.admission_decision_id=CASE WHEN s.admission_decision_id IS NULL THEN NULL
                                               ELSE (
    SELECT h.admission_decision_id
    FROM admission_decisions h
    WHERE h.subject_object_id IS NULL
      AND h.source_kind=o.source_kind
      AND h.source_id=o.source_id
      AND h.source_revision=o.source_revision
      AND h.commit_seq IS NOT NULL
      AND h.commit_seq<=:governing_as_of
    ORDER BY MAX(CASE CASE h.taint_class WHEN 'user_explicit' THEN 'normal' WHEN 'user_inferred' THEN 'normal' WHEN 'current_code' THEN 'normal' WHEN 'current_test' THEN 'normal' WHEN 'current_config' THEN 'normal' WHEN 'repo_untrusted_text' THEN 'normal' WHEN 'tool_untrusted_output' THEN 'normal' WHEN 'assistant_inference' THEN 'normal' WHEN 'memory_classifier_inference' THEN 'normal' WHEN 'personal' THEN 'sensitive' WHEN 'unclassifiable' THEN 'sensitive' ELSE 'secret' END WHEN 'normal' THEN 0 WHEN 'sensitive' THEN 1 ELSE 2 END,CASE h.sensitivity_class WHEN 'normal' THEN 0 WHEN 'sensitive' THEN 1 ELSE 2 END) DESC
    LIMIT 1
) END
             CROSS JOIN admission_decisions d
               ON d.subject_object_id=o.object_id
              AND d.source_kind=o.source_kind
      AND d.source_id=o.source_id
      AND d.source_revision=o.source_revision
              AND d.commit_seq>=o.created_commit_seq
              AND d.commit_seq<=:governing_as_of
             WHERE o.domain_id=:domain_id AND o.object_kind='decision' AND
               o.created_commit_seq<=:governing_as_of
               AND (o.invalidated_commit_seq IS NULL
                    OR :governing_as_of<o.invalidated_commit_seq)
               AND (:scope_dimension IS NULL
                    OR dec.scope_id IN (
                        SELECT t.scope_id FROM scope_term t
                        WHERE t.dimension=:scope_dimension
                          AND (t.operator NOT IN ('exact','set')
                               OR instr(:scope_value,'_REDACTED>')>0 OR instr(:scope_value,'<REDACTED:')>0 OR instr(:scope_value,'[redacted:operator]')>0
                               OR t.exact_value=:scope_value
                               OR instr(t.exact_value,'_REDACTED>')>0 OR instr(t.exact_value,'<REDACTED:')>0 OR instr(t.exact_value,'[redacted:operator]')>0
                               OR EXISTS(SELECT 1 FROM json_each(CAST(t.set_values AS TEXT))
                                         WHERE value=:scope_value
                                            OR instr(value,'_REDACTED>')>0 OR instr(value,'<REDACTED:')>0 OR instr(value,'[redacted:operator]')>0)))
                    OR dec.scope_id IS NULL
                    OR dec.scope_id NOT IN (
                        SELECT t.scope_id FROM scope_term t
                        WHERE t.dimension=:scope_dimension))
             