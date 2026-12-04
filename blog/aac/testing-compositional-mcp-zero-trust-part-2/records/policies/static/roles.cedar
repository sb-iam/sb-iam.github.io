permit(principal in Factory::Role::"assessor", action == Factory::Action::"get_issue", resource);

permit(principal in Factory::Role::"assessor", action == Factory::Action::"get_candidate", resource);

permit(principal in Factory::Role::"assessor", action == Factory::Action::"assess_issue", resource);

permit(principal in Factory::Role::"assessor", action == Factory::Action::"probe_factory", resource);

permit(principal in Factory::Role::"host", action == Factory::Action::"approve_route", resource);

permit(principal in Factory::Role::"host", action == Factory::Action::"approve_spec", resource);

permit(principal in Factory::Role::"host", action == Factory::Action::"approve_merge", resource);

permit(principal in Factory::Role::"host", action == Factory::Action::"remove_human_hold", resource);

permit(principal in Factory::Role::"host", action == Factory::Action::"pair", resource);

permit(principal in Factory::Role::"implementer", action == Factory::Action::"get_issue", resource);

permit(principal in Factory::Role::"implementer", action == Factory::Action::"get_candidate", resource);

permit(principal in Factory::Role::"implementer", action == Factory::Action::"propose_spec", resource);

permit(principal in Factory::Role::"implementer", action == Factory::Action::"claim_work", resource);

permit(principal in Factory::Role::"implementer", action == Factory::Action::"submit_candidate", resource);

permit(principal in Factory::Role::"implementer", action == Factory::Action::"request_build", resource);

permit(principal in Factory::Role::"reviewer", action == Factory::Action::"get_issue", resource);

permit(principal in Factory::Role::"reviewer", action == Factory::Action::"get_candidate", resource);

permit(principal in Factory::Role::"reviewer", action == Factory::Action::"review_candidate", resource);

permit(principal in Factory::Role::"service", action == Factory::Action::"admit_review", resource);

permit(principal in Factory::Role::"service", action == Factory::Action::"merge_candidate", resource);

permit(principal in Factory::Role::"service", action == Factory::Action::"park_issue", resource);

permit(principal in Factory::Role::"service", action == Factory::Action::"edit_issue", resource);

permit(principal in Factory::Role::"service", action == Factory::Action::"new_pr", resource);

permit(principal in Factory::Role::"service", action == Factory::Action::"dispatch_implementation", resource);

permit(principal in Factory::Role::"tester", action == Factory::Action::"get_issue", resource);

permit(principal in Factory::Role::"tester", action == Factory::Action::"get_candidate", resource);

permit(principal in Factory::Role::"tester", action == Factory::Action::"run_tests", resource);

permit(principal in Factory::Role::"tester", action == Factory::Action::"accept_candidate", resource);