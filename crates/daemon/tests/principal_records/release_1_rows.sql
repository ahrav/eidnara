-- The rows of a store that the build of the tag `contract-release-1` wrote: two rules of one project in one commit,
-- and a correction of the first in the next. `{P}` stands for the project's digest. The rows of the outbox, the
-- change events and the receipts are left out: no read of a record's key, revision or text uses them.
BEGIN;
PRAGMA defer_foreign_keys=ON;
INSERT INTO commit_log(commit_seq,transaction_id,writer_epoch,producer,operation_key,request_digest,recorded_at,actor,cause) VALUES
 (1,'01597c08f82b7313fa0fc584fc026824225f60eb04c30276ef198b192137373c',1,'plugin','{P}:commit:k0','d1a5ac9a015fac2ef7b341673635512a1511f41fe37d111b267f039eec5d4f58',1798331450874,'assistant','eidnara_memory'),
 (2,'3e30afb6e08e3ce7879902ca6187ac35b7b53d4a788fd600673f34379255f17d',1,'plugin','{P}:commit:k1','6ab9f1eb8f7d3388f4f9d586f66e99fd54080df2c446f0e58668b09c08a16dd0',1798331450880,'assistant','eidnara_memory');
INSERT INTO object_registry(object_id,object_kind,domain_id,source_kind,source_id,source_revision,created_commit_seq,invalidated_commit_seq,superseded_by,sensitivity_class) VALUES
 ('domain:memory','domain','memory','kernel_route','domain:memory',1,1,NULL,NULL,'normal'),
 ('domain:project-scopes','domain','project-scopes','kernel_route','domain:project-scopes',1,1,NULL,NULL,'normal'),
 ('project:{P}','scope','project-scopes','kernel_route','project:{P}',1,1,NULL,NULL,'normal'),
 ('early-2','decision','memory','assistant','lineage',4,1,NULL,NULL,'normal'),
 ('early-3','decision','memory','assistant','lineage',2,2,NULL,NULL,'normal'),
 ('early-1','decision','memory','assistant','lineage',1,1,2,'early-3','normal');
INSERT INTO domains(domain_id,object_id,name,created_commit_seq,invalidated_commit_seq,superseded_by,sensitivity_class) VALUES
 ('memory','domain:memory','memory',1,NULL,NULL,'normal'),
 ('project-scopes','domain:project-scopes','project-scopes',1,NULL,NULL,'normal');
INSERT INTO scopes(scope_id,object_id,domain_id,created_commit_seq,invalidated_commit_seq,superseded_by,sensitivity_class) VALUES
 ('project:{P}','project:{P}','project-scopes',1,NULL,NULL,'normal');
INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value) VALUES ('project:{P}',0,'project','exact','{P}');
INSERT INTO decisions(decision_id,object_id,proposition_id,scope_id,anchor_id,evidence_id,decision_kind,decision_payload,created_commit_seq,invalidated_commit_seq,superseded_by,sensitivity_class) VALUES
 ('d-early-1','early-1',NULL,'project:{P}',NULL,NULL,'PROJECT_RULES',CAST('{"summary":"first text","rationale":"said in release 1"}' AS BLOB),1,2,'early-3','normal'),
 ('d-early-2','early-2',NULL,'project:{P}',NULL,NULL,'PROJECT_RULES',CAST('{"summary":"second text","rationale":"said in release 1"}' AS BLOB),1,NULL,NULL,'normal'),
 ('d-early-3','early-3',NULL,'project:{P}',NULL,NULL,'PROJECT_RULES',CAST('{"summary":"third text","rationale":"said in release 1"}' AS BLOB),2,NULL,NULL,'normal');
INSERT INTO admission_decisions(admission_decision_id,subject_object_id,source_kind,source_id,source_revision,source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,outcome,sensitivity_class,policy_revision,reason,elevated_support,commit_seq,decided_at) VALUES
 ('1:00000000000000000000','early-1','assistant','lineage',1,'model_inference','assistant_inference','other','candidate','candidate','active','explicit_labeled','deny','normal',1,'kernel.commit',0,1,1798331450875),
 ('1:00000000000000000001','early-2','assistant','lineage',4,'model_inference','assistant_inference','other','candidate','candidate','active','explicit_labeled','deny','normal',1,'kernel.commit',0,1,1798331450875),
 ('2:00000000000000000000','early-3','assistant','lineage',2,'model_inference','assistant_inference','other','candidate','candidate','active','explicit_labeled','deny','normal',1,'kernel.commit',0,2,1798331450881);
COMMIT;
