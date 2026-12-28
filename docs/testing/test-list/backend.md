# Unit tests of the backend

Appendix of the [Test Specification](../../TestSpec.md), Section 2.4.2. One section for each component; every test is a Rust test function.

Names and results are those of CI run [51666012844](https://github.com/Ysk18/DuslerTiyatrosu/actions/runs/51666012844) of `main` at `25a66d73` (2026-12-24). A test ID is one test file; it passes when every test that runs in it passes.

## CMP-03 — API host

### UNIT-03.1 — `services/api/src/limits.rs` (4)

- `only_the_exact_upload_route_is_an_upload`
- `the_film_and_people_lists_are_searches_their_pages_are_not`
- `json_content_types_are_recognised`
- `the_size_in_the_413_message_is_exact`

### UNIT-03.2 — `services/api/src/openapi.rs` (1)

- `every_file_from_the_cdn_has_an_integrity_hash`

### UNIT-03.3 — `services/api/src/staging_demo.rs` (2)

- `the_decisions_take_the_stand_in_admin_as_parameters`
- `the_staff_rows_are_left_out_and_the_seven_demo_users_kept`

### UNIT-03.4 — `services/api/src/ws.rs` (3)

- `a_ping_that_cannot_be_sent_ends_the_socket`
- `a_close_that_cannot_be_sent_does_not_keep_the_socket`
- `a_client_that_stops_reading_is_let_go_when_a_frame_cannot_be_sent`

## CMP-04 — Kernel

### UNIT-04.1 — `crates/kernel/src/actor.rs` (12)

- `higher_roles_include_lower_ones`
- `lower_roles_are_forbidden`
- `actor_with_valid_token_reaches_the_handler`
- `missing_resolver_extension_is_internal`
- `bearer_scheme_is_case_insensitive`
- `actor_without_header_is_unauthorized`
- `optional_actor_with_invalid_token_is_unauthorized`
- `optional_actor_without_header_is_none`
- `non_bearer_scheme_is_unauthorized`
- `optional_actor_with_valid_token_is_some`
- `suspended_actor_is_forbidden_with_code`
- `resolver_runs_once_per_request`

### UNIT-04.2 — `crates/kernel/src/error.rs` (6)

- `email_not_verified_is_403_with_its_own_code`
- `account_suspended_is_403_with_its_own_code`
- `errors_have_a_stable_json_shape`
- `missing_rows_become_not_found`
- `rate_limited_sets_retry_after`
- `internal_details_are_hidden`

### UNIT-04.3 — `crates/kernel/src/events.rs` (3)

- `publishing_without_subscribers_is_fine`
- `sessions_revoked_is_delivered`
- `subscribers_receive_published_events`

### UNIT-04.4 — `crates/kernel/src/extract.rs` (3)

- `rejections_never_echo_values`
- `valid_body_reaches_the_handler`
- `rejections_use_the_error_contract`

## CMP-05 — Identity: authentication, access and admin

### UNIT-05.1 — `crates/identity/src/admin/users.rs` (1)

- `like_patterns_are_escaped`

### UNIT-05.2 — `crates/identity/src/config.rs` (8)

- `debug_output_hides_the_secret`
- `public_base_url_must_be_an_http_origin`
- `public_base_url_gives_the_origin`
- `public_base_url_is_normalised`
- `short_jwt_secret_is_an_error`
- `trusted_proxies_parse_cidrs`
- `unset_trusted_proxies_trust_nobody`
- `without_google_client_ids_startup_warns_that_google_is_disabled`

### UNIT-05.3 — `crates/identity/src/domain.rs` (29)

- `access_follows_the_rules_in_order`
- `a_suspension_reason_is_one_to_a_thousand_characters`
- `a_google_username_is_neutral_and_allowed`
- `check_username_reports_invalid_format`
- `check_username_reports_reserved`
- `country_is_trimmed_and_upper_cased`
- `effective_level_is_the_stricter`
- `email_is_trimmed`
- `email_key_is_lowercase`
- `email_must_be_a_bare_address_not_a_mailbox`
- `email_needs_one_at_and_a_dotted_domain`
- `only_the_supported_countries_are_accepted`
- `over_128_chars_skips_scoring`
- `parse_username_messages_unchanged`
- `email_longer_than_254_is_rejected`
- `common_password_is_rejected_with_a_hint`
- `password_containing_the_username_scores_low`
- `password_length_counts_characters`
- `password_longer_than_128_is_rejected`
- `password_shorter_than_10_is_rejected`
- `preview_table`
- `reserved_usernames_are_rejected`
- `hints_lower_the_score`
- `username_is_lowercased`
- `suspension_ends_by_role`
- `username_length_3_to_30`
- `username_rejects_other_characters`
- `strong_passphrase_is_accepted`
- `strength_matches_check_password_on_a_table`

### UNIT-05.4 — `crates/identity/src/google.rs` (1)

- `max_age_is_read_from_cache_control`

### UNIT-05.5 — `crates/identity/src/mail.rs` (14)

- `attempt_mail_links_to_login_and_reset`
- `changed_mail_shows_istanbul_time`
- `google_linked_mail_names_the_google_address_and_the_way_back`
- `headings_keep_e_mail_together`
- `every_placeholder_is_filled_and_no_support_line`
- `istanbul_time_crosses_midnight`
- `html_values_are_escaped`
- `memory_mailer_records_mail`
- `role_changed_mail_names_the_user_both_roles_and_the_admin`
- `reset_mail_says_it_disconnects_google`
- `smtp_mailer_needs_a_bare_from_address`
- `the_recipient_is_the_bare_address_never_a_mailbox`
- `verify_mail_contains_the_link_and_ignore_notice`
- `smtp_failure_is_logged_without_the_link_and_send_returns_at_once`

### UNIT-05.6 — `crates/identity/src/password.rs` (7)

- `malformed_hash_verifies_false`
- `print_demo_password_hash` — **not run** (marked `#[ignore]`)
- `weaker_parameters_need_a_rehash`
- `hash_uses_argon2id_defaults`
- `missing_hash_verifies_false`
- `password_hash_verifies`
- `wrong_password_does_not_verify`

### UNIT-05.7 — `crates/identity/src/service/google.rs` (3)

- `a_generated_name_of_a_deleted_account_is_skipped`
- `generated_names_are_neutral_and_vary`
- `a_taken_generated_name_is_skipped`

### UNIT-05.8 — `crates/identity/src/tokens.rs` (8)

- `access_token_round_trips`
- `alg_none_token_is_rejected`
- `expired_access_token_is_rejected`
- `garbage_is_rejected`
- `hash_opaque_matches_the_issued_hash`
- `opaque_tokens_are_unique_and_43_chars`
- `token_signed_with_another_secret_is_rejected`
- `wrong_audience_or_issuer_is_rejected`

### UNIT-05.9 — `crates/identity/src/tombstone.rs` (4)

- `a_tombstone_holds_for_30_days`
- `an_email_and_a_username_never_share_a_hash`
- `case_does_not_matter`
- `the_hash_depends_on_the_secret`

### UNIT-05.10 — `crates/identity/tests/account_settings.rs` (23)

- `demo_passwords_set_it`
- `google_only_account_has_null`
- `a_new_account_starts_in_turkey`
- `country_change_is_returned_and_kept_after_a_new_login`
- `change_and_reset_move_it`
- `invalid_country_is_validation_and_changes_nothing`
- `invalid_or_reserved_username_is_validation`
- `login_rehash_does_not_move_it`
- `me_returns_the_current_user`
- `register_sets_password_changed_at`
- `password_change_is_all_or_nothing`
- `password_change_keeps_only_the_current_session`
- `sixth_username_change_in_a_day_is_rate_limited`
- `sixth_password_change_in_15_minutes_is_rate_limited`
- `the_country_can_be_changed_freely`
- `username_change_frees_the_old_name`
- `username_change_to_a_taken_name_is_conflict`
- `sixth_password_change_of_an_account_in_15_minutes_is_rate_limited`
- `weak_new_password_is_validation`
- `wrong_current_password_is_unauthorized`
- `wrong_passwords_of_another_session_do_not_block_my_change`
- `wrong_passwords_of_one_session_share_one_budget_across_change_and_deletion`
- `wrong_passwords_of_many_sessions_reach_a_ceiling_per_account`

### UNIT-05.11 — `crates/identity/tests/admin_history.rs` (7)

- `the_operator_has_no_decider`
- `history_pages`
- `deleted_deciders_read_deleted`
- `history_lists_role_changes_and_suspensions_with_who_and_when`
- `the_user_page_names_the_verified_type_and_since_when`
- `verification_decisions_are_in_the_history`
- `unknown_users_and_non_admins`

### UNIT-05.12 — `crates/identity/tests/admin_roles.rs` (18)

- `a_deleted_admin_keeps_their_name_on_the_row`
- `a_demoted_admin_cannot_change_roles_with_an_old_actor`
- `a_suspended_user_cannot_be_made_staff`
- `an_admin_promotes_and_demotes_with_a_history_row`
- `a_role_change_without_confirmation_changes_nothing`
- `nothing_changed_sends_nothing`
- `every_admin_and_the_user_are_told`
- `own_role_is_forbidden`
- `own_role_refusals_count_towards_the_limit`
- `a_wrong_password_changes_nothing`
- `the_same_role_changes_nothing_and_writes_no_row`
- `two_admins_demoting_each_other_at_once_leave_one`
- `the_admins_password_confirms_every_direction`
- `role_changes_are_rate_limited`
- `a_google_only_admin_confirms_with_google`
- `unknown_and_unverified_users_are_not_found`
- `users_and_moderators_cannot_change_roles`
- `wrong_confirmations_are_limited`

### UNIT-05.13 — `crates/identity/tests/admin_stats.rs` (3)

- `a_missing_doubled_or_failing_count_is_an_error`
- `statistics_add_up_every_source`
- `only_admins_see_statistics`

### UNIT-05.14 — `crates/identity/tests/admin_suspensions.rs` (11)

- `a_lift_needs_a_reason_of_one_to_a_thousand_characters`
- `a_demoted_admin_cannot_suspend_or_lift_with_an_old_actor`
- `admin_suspension_rules`
- `an_admin_suspends_without_an_end`
- `lifting_stores_the_reason`
- `lifting_without_an_active_suspension_conflicts`
- `moderators_and_users_neither_suspend_nor_lift_here`
- `a_suspension_ends_by_itself`
- `the_queue_records_the_queue_and_the_moderator`
- `suspensions_and_lifts_are_rate_limited`
- `lifting_restores_access_and_names_the_admin`

### UNIT-05.15 — `crates/identity/tests/admin_users.rs` (11)

- `bounds_are_validation`
- `detail_shows_the_active_suspension_and_who`
- `a_deleted_decider_reads_deleted`
- `an_ended_suspension_is_not_active`
- `only_admins_list_users`
- `search_by_part_of_a_username_or_email`
- `filters_and_sort`
- `pages_and_total`
- `the_verified_filter_agrees_with_verification`
- `unverified_accounts_are_not_listed`
- `wildcards_are_literal`

### UNIT-05.16 — `crates/identity/tests/blocks.rs` (14)

- `a_suspended_user_stays_in_my_blocked_list`
- `blocking_again_is_ok_after_the_target_was_suspended_or_blocked_back`
- `blocking_a_user_who_blocked_me_private_or_suspended_is_ok`
- `a_deleted_account_takes_its_blocks_along`
- `blocking_twice_keeps_one_block_and_one_event`
- `blocking_back_keeps_two_independent_blocks`
- `blocking_hides_both_ways`
- `blocking_an_unknown_or_unverified_user_is_not_found`
- `blocking_yourself_is_invalid`
- `the_block_route_is_rate_limited`
- `blocks_of_names_only_the_users_one_blocked`
- `the_blocked_list_is_paged_newest_first`
- `unblocking_restores_visibility`
- `unblocking_removes_only_my_direction`

### UNIT-05.17 — `crates/identity/tests/cleanup.rs` (3)

- `cleanup_sweeps_expired_tickets`
- `cleanup_deletes_expired_tokens_and_keeps_reuse_evidence`
- `cleanup_deletes_accounts_unverified_for_seven_days`

### UNIT-05.18 — `crates/identity/tests/client_ip.rs` (6)

- `peer_address_is_used_without_a_trusted_proxy`
- `x_forwarded_for_is_ignored`
- `malformed_x_real_ip_falls_back_to_the_peer`
- `missing_connect_info_falls_back_to_localhost`
- `x_real_ip_is_ignored_from_an_untrusted_peer`
- `x_real_ip_is_used_from_a_trusted_proxy`

### UNIT-05.19 — `crates/identity/tests/delete_account.rs` (27)

- `a_failed_commit_closes_the_sockets_and_runs_no_step_work`
- `a_failing_step_rolls_back_the_writes_of_earlier_steps`
- `a_failing_step_deletes_nothing_answers_500_and_logs_nothing_personal`
- `a_deletion_dropped_during_its_commit_still_tells_everyone`
- `a_step_reaches_clones_made_before_it_was_registered`
- `a_step_runs_before_the_row_goes_and_sees_the_user`
- `admin_cannot_delete_their_account`
- `after_commit_work_runs_only_once_the_deletion_committed`
- `concurrent_deletes_both_answer_ok`
- `delete_cascades_to_sessions_tokens_and_suspensions`
- `delete_publishes_sessions_revoked_and_refresh_fails`
- `delete_removes_the_user`
- `another_google_account_cannot_confirm`
- `an_old_google_token_cannot_confirm`
- `an_account_with_a_password_still_confirms_with_it`
- `delete_waiting_on_a_concurrent_delete_is_ok`
- `google_only_account_asks_for_a_password_when_google_is_off`
- `google_only_account_confirms_with_a_fresh_google_token`
- `google_only_account_needs_a_google_token`
- `delete_with_an_account_already_gone_is_ok`
- `deletion_racing_refresh_never_fails_internally`
- `login_racing_deletion_is_unauthorized`
- `steps_do_not_run_when_the_deletion_is_refused`
- `sixth_attempt_in_15_minutes_is_rate_limited`
- `suspension_by_a_deleted_moderator_keeps_the_name`
- `wrong_password_is_validation_and_deletes_nothing`
- `wrong_confirmations_of_another_session_do_not_block_deletion`

### UNIT-05.20 — `crates/identity/tests/deletion_cooling_off.rs` (8)

- `a_tombstone_keeps_only_hashes_and_the_time`
- `a_rename_committed_while_the_deletion_waits_is_the_name_held`
- `registering_a_deleted_address_within_30_days_answers_as_usual_and_creates_nothing`
- `after_30_days_the_address_and_the_username_are_free_again`
- `the_clean_up_deletes_tombstones_older_than_30_days`
- `the_deleted_username_stays_taken_for_30_days`
- `a_google_sign_up_with_a_deleted_address_is_refused`
- `a_google_sign_up_does_not_take_a_deleted_username`

### UNIT-05.21 — `crates/identity/tests/dummy_hash.rs` (1)

- `building_the_service_prepares_the_dummy_hash`

### UNIT-05.22 — `crates/identity/tests/google_link.rs` (19)

- `an_invalid_google_token_is_validation_not_unauthorized`
- `a_mail_failure_does_not_undo_the_link_and_logs_no_address`
- `an_account_made_with_google_cannot_link_another_and_gets_no_notice`
- `a_session_ended_meanwhile_can_neither_link_nor_unlink`
- `link_adds_google_to_my_account`
- `junk_link_attempts_of_one_session_leave_the_others_alone`
- `link_attempts_never_use_up_the_owners_unlink`
- `link_sends_one_notice_naming_the_google_address`
- `linking_a_google_account_of_someone_else_is_conflict_and_sends_nothing`
- `linking_again_after_an_unlink_sends_a_new_notice`
- `linking_a_second_google_account_is_conflict_and_sends_nothing_more`
- `linking_the_same_google_account_again_is_ok_and_sends_no_second_notice`
- `linking_without_google_configured_is_not_found`
- `unlink_ends_every_other_session_and_keeps_this_one`
- `unlink_in_a_handoff_browser_keeps_it_and_its_app_session`
- `unlink_without_password_is_conflict`
- `only_new_links_count_towards_the_accounts_hourly_links`
- `unlink_removes_the_link`
- `unlink_with_nothing_linked_ends_no_session`

### UNIT-05.23 — `crates/identity/tests/google_sign_in.rs` (25)

- `a_mail_failure_on_auto_link_keeps_the_link_and_the_session`
- `a_new_google_account_sends_no_notice`
- `a_generated_username_tells_nothing_about_the_e_mail`
- `a_new_google_user_gets_a_verified_account_without_password`
- `a_session_needs_the_link_to_still_exist`
- `a_pending_account_is_replaced_by_a_verified_google_account`
- `a_pending_account_replaced_by_google_sends_no_notice`
- `a_refused_auto_link_sends_no_notice`
- `an_address_google_does_not_vouch_for_cannot_sign_up`
- `a_suspended_account_is_not_auto_linked_and_gets_no_notice`
- `a_workspace_auto_link_sends_one_notice`
- `a_workspace_address_auto_links`
- `an_unvouched_google_sign_up_keeps_a_pending_registration`
- `an_address_google_does_not_vouch_for_does_not_auto_link`
- `an_auto_link_sends_one_notice`
- `concurrent_first_sign_ins_make_one_account`
- `an_unvouched_refusal_says_nothing_about_the_account`
- `generated_username_is_found_in_one_lookup`
- `google_disabled_is_not_found`
- `auto_link_refuses_an_account_linked_to_another_google_account`
- `invalid_token_is_unauthorized_and_creates_nothing`
- `sign_in_is_rate_limited_per_ip`
- `known_subject_logs_into_the_same_account`
- `google_email_of_a_verified_account_links_to_it`
- `suspended_user_gets_account_suspended_and_no_session`

### UNIT-05.24 — `crates/identity/tests/google_verify.rs` (19)

- `a_valid_token_gives_subject_and_email`
- `a_failing_fetch_does_not_let_unknown_kids_hammer_google`
- `a_token_issued_in_the_future_is_refused`
- `both_issuer_spellings_are_accepted`
- `bad_signature_is_refused`
- `a_token_without_subject_or_email_is_refused`
- `expired_token_is_refused`
- `cached_keys_still_work_while_google_is_unreachable`
- `other_algorithms_are_refused`
- `http_keys_read_the_jwks_and_max_age`
- `keys_are_cached_until_max_age`
- `unreachable_keys_are_an_internal_error_not_a_bad_token`
- `unknown_kid_right_after_a_fetch_does_not_refetch`
- `unknown_kid_refetches_once`
- `without_max_age_keys_are_cached_five_minutes`
- `wrong_audience_is_refused`
- `wrong_issuer_is_refused`
- `unverified_google_email_is_refused`
- `google_vouches_for_gmail_and_workspace_addresses_only`

### UNIT-05.25 — `crates/identity/tests/grant_admin.rs` (4)

- `unknown_or_unverified_email_is_refused`
- `second_run_changes_nothing`
- `a_suspended_account_is_not_made_admin`
- `grants_admin_to_a_verified_account`

### UNIT-05.26 — `crates/identity/tests/layering.rs` (1)

- `sql_lives_only_in_store`

### UNIT-05.27 — `crates/identity/tests/login.rs` (17)

- `concurrent_wrong_passwords_never_exceed_the_failure_limit`
- `a_login_rehash_never_undoes_a_concurrent_password_change`
- `google_only_account_cannot_log_in_with_a_password`
- `login_rehashes_outdated_hashes`
- `five_failures_throttle_that_email_from_that_address_only`
- `login_returns_tokens_for_a_verified_user`
- `malformed_emails_do_not_create_limiter_keys`
- `staff_role_is_in_the_profile`
- `failed_logins_from_one_ipv6_64_share_one_budget`
- `successful_logins_do_not_consume_the_failure_budget`
- `suspended_user_gets_account_suspended`
- `unknown_email_is_unauthorized_with_the_same_message`
- `unverified_user_gets_email_not_verified`
- `wrong_password_is_unauthorized`
- `fifty_failures_from_many_addresses_throttle_the_email_everywhere`
- `successful_logins_from_one_address_are_not_limited`
- `thirty_failed_logins_in_a_minute_limit_the_address`

### UNIT-05.28 — `crates/identity/tests/password_reset.rs` (31)

- `a_link_works_until_30_minutes`
- `a_new_link_replaces_the_older_one`
- `a_login_racing_a_reset_leaves_no_old_password_session`
- `a_handoff_redeem_racing_a_reset_leaves_no_session`
- `a_verification_link_is_not_a_reset_link`
- `a_suspended_user_can_reset_but_not_log_in`
- `a_used_link_is_rejected`
- `an_expired_link_is_rejected`
- `a_password_change_racing_a_reset_does_not_undo_it`
- `check_refuses_used_expired_and_superseded_links`
- `check_accepts_a_fresh_link_and_does_not_use_it`
- `check_shares_the_reset_rate_limit`
- `concurrent_resets_with_one_token_succeed_once`
- `forgot_answers_as_usual_when_the_mail_service_is_down`
- `forgot_for_unknown_email_is_ok_and_sends_nothing`
- `forgot_and_resend_have_separate_budgets`
- `forgot_over_the_email_limit_is_silent`
- `forgot_over_the_ip_limit_is_rate_limited`
- `forgot_sends_a_30_minute_reset_link`
- `malformed_email_on_forgot_is_validation`
- `forgot_racing_deletion_never_fails_internally`
- `google_only_account_sets_a_password`
- `reset_answers_as_usual_when_the_mail_service_is_down`
- `reset_is_all_or_nothing`
- `reset_revokes_every_session_and_publishes_once`
- `reset_sets_the_new_password_and_sends_the_changed_notice`
- `thirty_first_reset_in_a_minute_from_one_ip_is_rate_limited`
- `reset_verifies_an_unverified_account`
- `unknown_link_is_rejected`
- `weak_password_keeps_the_link_usable`
- `reset_removes_the_google_link_with_the_sessions`

### UNIT-05.29 — `crates/identity/tests/password_strength.rs` (3)

- `too_long_hints_are_validation`
- `sixty_first_request_is_rate_limited`
- `strong_password_is_ok_and_weak_has_a_reason`

### UNIT-05.30 — `crates/identity/tests/policy.rs` (12)

- `an_unverified_account_is_not_found`
- `anyone_sees_a_normal_users_content`
- `is_suspended_is_real`
- `each_section_reads_its_own_level`
- `suspended_now_lists_only_active_suspensions`
- `nobody_is_blocked_or_opted_out_yet`
- `there_are_six_privacy_sections`
- `owner_sees_own_content_while_suspended`
- `suspended_owner_is_hidden_from_users_and_anonymous`
- `suspended_owner_is_visible_to_moderators_only_in_tools`
- `visible_owners_filters_suspended_owners`
- `unknown_owner_is_not_found`

### UNIT-05.31 — `crates/identity/tests/policy_table.rs` (6)

- `the_lookup_is_bound_once_for_every_clone`
- `matches_only_fails_closed_without_a_lookup`
- `a_failing_match_lookup_hides_nothing_more`
- `an_unknown_owner_is_not_found_even_in_tools`
- `visible_owners_matches_ensure_can_view`
- `the_policy_table`

### UNIT-05.32 — `crates/identity/tests/privacy.rs` (8)

- `a_partial_update_changes_only_the_given_fields`
- `a_new_account_is_public_everywhere_and_shares_ratings`
- `a_deleted_account_takes_its_settings_along`
- `an_empty_change_changes_nothing`
- `twin_opt_outs_lists_only_users_who_turned_it_off`
- `privacy_changes_are_rate_limited`
- `preview_follows_the_stored_levels`
- `preview_agrees_with_access_policy`

### UNIT-05.33 — `crates/identity/tests/rate_limits.rs` (12)

- `limit_keys_group_ipv6_by_64_and_unmap_ipv4`
- `peek_does_not_consume`
- `keys_are_independent`
- `peek_does_not_store_keys`
- `quota_allows_exactly_the_configured_number`
- `refund_gives_back_one_attempt`
- `refunding_the_last_attempt_forgets_the_key`
- `retry_after_is_rounded_up_to_whole_seconds`
- `identity_rules_have_the_spec_quotas`
- `retain_recent_keeps_active_keys`
- `refusals_do_not_extend_the_wait`
- `the_window_slides`

### UNIT-05.34 — `crates/identity/tests/refresh.rs` (12)

- `expired_refresh_token_is_unauthorized`
- `refresh_for_an_unverified_user_is_unauthorized`
- `concurrent_refresh_with_same_token_revokes_session`
- `refresh_after_absolute_expiry_is_unauthorized`
- `refresh_for_suspended_user_is_forbidden`
- `refresh_token_never_outlives_the_session`
- `refresh_rotates_the_token`
- `refresh_racing_the_cleanup_never_fails_internally`
- `unknown_refresh_token_is_unauthorized`
- `reuse_revokes_session`
- `thirty_failed_refreshes_in_a_minute_limit_only_failures_of_the_address`
- `successful_refreshes_from_one_address_are_not_limited`

### UNIT-05.35 — `crates/identity/tests/register.rs` (14)

- `malformed_input_is_validation`
- `register_answers_202_when_the_mail_service_is_down`
- `pending_account_username_is_free_for_its_replacement`
- `register_creates_an_unverified_user_and_sends_a_link`
- `register_with_a_pending_email_replaces_the_pending_account`
- `register_with_a_taken_username_is_conflict`
- `attempt_notices_share_the_resend_budget`
- `register_with_a_verified_email_sends_a_notice_and_creates_nothing`
- `register_with_different_case_hits_the_same_account`
- `taken_username_is_conflict_whatever_the_email`
- `weak_password_is_validation`
- `verification_mails_from_register_share_the_resend_budget`
- `registrations_from_one_ipv6_64_share_one_budget`
- `thirty_first_registration_per_hour_from_one_ip_is_rate_limited`

### UNIT-05.36 — `crates/identity/tests/resolver.rs` (10)

- `expired_session_is_unauthorized`
- `garbage_token_is_unauthorized_without_a_query`
- `expired_access_token_is_unauthorized`
- `deleted_user_is_unauthorized`
- `revoked_session_is_unauthorized`
- `lifted_or_ended_suspension_no_longer_blocks`
- `role_change_takes_effect_on_the_next_request`
- `suspended_user_is_account_suspended`
- `valid_token_resolves_to_actor_with_session`
- `unverified_user_is_unauthorized`

### UNIT-05.37 — `crates/identity/tests/schema.rs` (6)

- `every_foreign_key_column_is_indexed`
- `a_google_identity_belongs_to_one_user_and_goes_with_it`
- `a_user_starts_in_turkey_and_the_country_is_two_capital_letters`
- `migrations_create_the_accounts_schema`
- `usernames_are_stored_lowercase_only`
- `records_about_others_keep_the_name_of_a_deleted_user`

### UNIT-05.38 — `crates/identity/tests/sessions.rs` (4)

- `logout_without_or_with_an_unknown_token_is_ok`
- `logout_twice_publishes_once`
- `logout_all_revokes_every_session_and_publishes_once`
- `logout_revokes_only_that_session`

### UNIT-05.39 — `crates/identity/tests/staff_user_cards.rs` (6)

- `staff_user_cards_need_moderator`
- `more_than_100_ids_is_internal`
- `repeated_ids_count_once`
- `counts_lifted_and_ended_suspensions`
- `unverified_left_out`
- `suspended_now_flag`

### UNIT-05.40 — `crates/identity/tests/suspend.rs` (12)

- `a_suspension_ends_by_itself`
- `a_moderator_suspends_for_at_most_thirty_days`
- `a_suspended_user_cannot_be_suspended_again`
- `a_concurrent_promotion_wins_over_a_suspension`
- `a_user_cannot_suspend`
- `nobody_suspends_themselves`
- `only_an_admin_suspends_indefinitely`
- `an_unknown_user_is_not_found`
- `the_reason_is_one_to_a_thousand_characters`
- `the_end_must_be_in_the_future`
- `staff_cannot_be_suspended`
- `the_next_request_answers_account_suspended`

### UNIT-05.41 — `crates/identity/tests/suspension_notice.rs` (15)

- `google_proof_is_404_without_google_sign_in`
- `failed_refresh_proofs_never_refuse_a_valid_one_from_the_same_address`
- `expired_or_unknown_refresh_token_is_401`
- `indefinite_suspension_has_null_end`
- `lifted_or_ended_suspension_is_404`
- `not_suspended_is_404`
- `old_rotated_refresh_token_is_401_and_revokes_nothing`
- `password_proof_returns_notice`
- `refresh_token_proof_issues_and_rotates_nothing`
- `refresh_token_proof_returns_reason_and_end`
- `google_proof_returns_notice`
- `unknown_email_is_401`
- `unverified_account_is_404`
- `wrong_password_is_401_and_counts_as_a_login_failure`
- `password_proofs_share_logins_per_ip_failure_limit`

### UNIT-05.42 — `crates/identity/tests/testing_helpers.rs` (2)

- `user_inserts_a_verified_account_without_a_password`
- `suspend_and_set_role_take_effect_on_the_next_request`

### UNIT-05.43 — `crates/identity/tests/username_available.rs` (7)

- `free_name_is_available`
- `reserved_and_invalid_answer_reasons_without_query`
- `sixty_first_check_in_a_minute_is_rate_limited`
- `own_name_is_available_to_its_owner`
- `taken_name_is_taken_in_any_case`
- `unverified_accounts_name_is_taken`
- `own_name_is_taken_for_others`

### UNIT-05.44 — `crates/identity/tests/usernames.rs` (4)

- `no_ids_need_no_query`
- `unknown_pending_or_impossible_names_are_not_found`
- `a_username_finds_its_verified_account_in_any_case`
- `known_ids_map_to_their_current_names`

### UNIT-05.45 — `crates/identity/tests/verify_email.rs` (16)

- `malformed_email_on_resend_is_validation`
- `checks_are_rate_limited_per_ip`
- `expired_link_is_rejected`
- `resend_for_unknown_email_is_ok_and_sends_nothing`
- `resend_for_a_verified_account_sends_nothing`
- `resend_over_the_ip_limit_is_rate_limited`
- `a_wrong_password_does_not_verify_and_keeps_the_link`
- `resend_invalidates_older_links`
- `resend_over_the_limit_is_silent`
- `the_check_names_the_account_without_verifying`
- `resend_works_after_the_mail_service_is_back`
- `unknown_link_is_rejected`
- `the_newest_link_of_someone_elses_registration_needs_their_password`
- `valid_link_verifies_once`
- `verify_racing_deletion_never_fails_internally`
- `wrong_passwords_share_the_login_failure_budget`

### UNIT-05.46 — `crates/identity/tests/web_handoff.rs` (16)

- `a_session_without_a_recorded_client_counts_as_web`
- `a_session_made_by_a_code_cannot_issue_another`
- `a_web_login_is_not_tied_to_the_app`
- `a_password_change_in_the_browser_keeps_the_browser_logged_in`
- `a_web_session_the_clean_up_left_without_its_app_session_is_ended`
- `a_ws_ticket_is_not_a_handoff_code`
- `a_web_session_cannot_issue_a_code`
- `an_expired_app_session_ends_the_web_sessions_refresh`
- `code_expires_after_60_seconds`
- `code_of_a_revoked_session_is_unauthorized`
- `code_of_a_suspended_user_is_account_suspended`
- `code_redeems_once_into_a_new_session`
- `eleventh_code_in_a_minute_is_rate_limited`
- `logging_out_in_the_app_ends_the_web_session_its_code_made`
- `logging_out_in_the_browser_leaves_the_app_logged_in`
- `reuse_of_the_apps_refresh_token_ends_the_web_session`

### UNIT-05.47 — `crates/identity/tests/ws_ticket.rs` (12)

- `active_session_passes_the_recheck`
- `revoked_session_fails_the_recheck`
- `deleted_user_fails_the_recheck`
- `suspended_user_fails_the_recheck`
- `sweep_removes_expired_tickets`
- `thirty_first_ticket_in_a_minute_is_rate_limited`
- `ticket_expires_after_30_seconds`
- `ticket_carries_the_current_role`
- `unknown_ticket_is_unauthorized`
- `ticket_for_a_suspended_user_is_account_suspended`
- `ticket_redeems_once`
- `ticket_for_a_revoked_session_is_unauthorized`

## CMP-06 — Identity: verified accounts

### UNIT-06.1 — `crates/identity/src/verification/domain.rs` (7)

- `a_rejection_reason_is_optional_trimmed_and_limited`
- `a_valid_form_is_trimmed`
- `every_refusal_starts_with_the_field_it_refuses`
- `line_breaks_are_allowed_but_other_control_characters_are_not`
- `only_plain_https_links_are_accepted`
- `stored_values_map_back`
- `the_description_length_is_counted_in_characters_after_trimming`

### UNIT-06.2 — `crates/identity/tests/verification.rs` (31)

- `a_501_character_description_is_refused`
- `a_refused_or_lost_decision_publishes_nothing`
- `a_deleted_admin_s_decision_keeps_their_name`
- `a_failed_card_lookup_still_answers_the_stored_decision`
- `a_rejection_needs_no_reason_and_a_too_long_one_changes_nothing`
- `a_revocation_by_a_deleted_admin_stays_revoked`
- `a_second_application_while_one_is_pending_is_refused`
- `a_revocation_needs_a_reason_and_the_applicant_sees_it`
- `a_user_who_never_applied_has_no_status`
- `a_second_decision_changes_nothing`
- `a_user_may_apply_three_times_a_day`
- `a_verified_account_cannot_change_its_username`
- `admin_answers_name_the_applicant_and_when_they_joined`
- `account_types_name_only_verified_users`
- `account_types_agree_with_is_verified`
- `an_admin_cannot_decide_on_their_own_application`
- `an_invalid_form_stores_nothing`
- `an_application_is_stored_as_pending_and_listed_for_admins`
- `an_unknown_application_is_not_found`
- `approval_makes_the_user_verified`
- `deleting_an_account_deletes_its_applications`
- `each_decision_publishes_one_event_for_the_applicant`
- `is_verified_answers_for_many_users_at_once`
- `only_admins_decide_list_and_revoke`
- `pending_count_counts_only_pending`
- `pending_applications_carry_profile_cards`
- `pending_applications_are_listed_oldest_first_page_by_page`
- `pending_count_is_admin_only`
- `revocation_removes_the_tick_and_the_user_may_apply_again`
- `unbound_cards_give_null`
- `rejection_leaves_the_user_unverified_and_they_may_apply_again`

## CMP-07 — Catalog

### UNIT-07.1 — `crates/catalog/src/domain.rs` (32)

- `country_defaults_to_turkey_and_needs_two_capitals`
- `fetch_window_allows_per_minute_and_per_client_then_resets`
- `date_part_accepts_dates_and_timestamps_only`
- `film_search_reads_sort`
- `genre_match_defaults_to_any`
- `ids_are_positive_whole_numbers`
- `film_search_reads_every_parameter`
- `is_upcoming_only_after_today`
- `keeps_main_cast_and_key_crew_only`
- `film_search_defaults_and_limits`
- `logo_from_lowest_display_priority`
- `mubi_search_url_encodes_the_title`
- `month_slice_ends_on_the_last_day_of_the_month`
- `none_without_dates`
- `mubi_maps_and_its_channel_does_not`
- `platform_links_are_unique_ordered_and_encode_the_title`
- `person_role_reads_director_and_actor`
- `provider_groups_map_to_stream_rent_buy`
- `platform_links_collect_kinds_in_order`
- `release_date_falls_back_to_primary`
- `release_date_prefers_turkish`
- `stored_provider_kinds_are_read_back`
- `popular_limit_stays_between_one_and_the_maximum`
- `tmdb_providers_map_to_the_platforms`
- `search_patterns_escape_like_wildcards_and_narrow_short_text`
- `unknown_genre_match_is_422`
- `unknown_sort_is_422`
- `turkish_release_falls_back_to_limited_then_any_type`
- `turkish_release_prefers_the_earliest_theatrical_date`
- `year_of_unix_seconds_handles_year_boundaries`
- `year_slice_covers_the_whole_year`
- `year_splits_into_twelve_months_and_months_do_not_split`

### UNIT-07.2 — `crates/catalog/src/tmdb.rs` (2)

- `retry_wait_uses_retry_after_and_caps_it`
- `debug_never_shows_the_access_token`

### UNIT-07.3 — `crates/catalog/tests/details_eviction.rs` (6)

- `deletes_the_people_left_without_credits`
- `deletes_details_not_viewed_for_thirty_days`
- `deletes_every_old_row_in_one_run`
- `a_person_credited_meanwhile_is_kept`
- `summaries_keep_the_runtime_and_the_directors`
- `keeps_only_the_most_recently_viewed_details_over_the_cap`

### UNIT-07.4 — `crates/catalog/tests/film_api.rs` (45)

- `a_film_that_is_not_out_has_an_upcoming_release`
- `a_failed_fetch_is_not_repeated_for_ten_minutes`
- `a_film_tmdb_does_not_know_takes_one_fetch_a_day`
- `a_page_opened_after_the_clean_up_fetches_the_details_again`
- `actor_role_leaves_out_directors`
- `all_returns_films_with_both`
- `a_very_short_search_matches_whole_titles_and_word_starts`
- `an_opening_moves_last_viewed_at_at_most_once_a_day`
- `an_unknown_film_or_person_is_not_found`
- `director_role_leaves_out_actors`
- `director_filter_finds_films_known_only_from_person_films`
- `any_returns_films_with_either_genre`
- `genres_are_listed_by_name`
- `each_filter_and_a_combination_keep_only_matching_films`
- `film_page_uses_turkish_date_when_known`
- `film_page_falls_back_to_primary_date`
- `invalid_search_parameters_are_refused`
- `no_date_is_null_and_not_turkish`
- `mubi_shows_last`
- `newest_orders_by_release_date`
- `no_genre_means_no_filter_for_any`
- `no_role_lists_everyone`
- `on_demand_fetches_are_limited_per_minute`
- `one_client_cannot_use_up_the_fetches_of_everyone`
- `person_page_cards_carry_directors`
- `people_search_can_ask_for_directors_or_actors`
- `people_search_finds_names_best_match_first`
- `person_page_has_known_for_department`
- `platforms_follow_the_country_and_are_hidden_without_data`
- `results_come_in_pages_of_twenty`
- `prime_video_offered_as_stream_and_rent_has_both_kinds`
- `rating_orders_by_vote_average`
- `search_cards_carry_directors_when_details_stored`
- `role_filter_finds_people_known_only_from_person_films`
- `search_finds_full_and_partial_titles_and_typos`
- `search_cards_have_empty_directors_without_details`
- `search_takes_percent_and_underscore_literally`
- `summaries_carry_the_release_date`
- `the_first_opening_fetches_the_details_once`
- `stored_details_are_shown_without_calling_tmdb`
- `the_person_page_fetches_the_biography_once_and_lists_the_filmography`
- `total_counts_all_pages`
- `total_respects_filters`
- `tmdb_down_slow_or_missing_shows_the_film_without_details`
- `without_text_the_most_popular_come_first`

### UNIT-07.5 — `crates/catalog/tests/initial_import.rs` (8)

- `a_network_error_never_records_or_shows_the_token`
- `records_a_failed_run_when_tmdb_is_down`
- `a_film_whose_details_fail_does_not_stop_the_import`
- `imports_the_film_list_and_the_permanent_details`
- `retries_when_tmdb_answers_too_many_requests`
- `stores_shared_providers_in_id_order_so_parallel_writers_do_not_deadlock`
- `splits_a_year_with_too_many_pages_into_months`
- `stores_the_film_list_in_id_order_so_parallel_writers_do_not_deadlock`

### UNIT-07.6 — `crates/catalog/tests/person_page.rs` (6)

- `person_films_character_only_for_cast`
- `an_answer_without_movie_credits_still_counts_as_fetched`
- `films_outside_the_catalogue_are_left_out`
- `filmography_lists_catalogue_films_without_details`
- `refetch_after_30_days`
- `tmdb_down_shows_stored_filmography`

### UNIT-07.7 — `crates/catalog/tests/platform_links.rs` (6)

- `invalid_country_is_validation`
- `over_1000_films_is_validation`
- `films_without_providers_left_out`
- `country_none_is_turkey`
- `platform_links_for_many_films_one_query`
- `same_answer_as_the_film_page`

### UNIT-07.8 — `crates/catalog/tests/popular.rs` (3)

- `returns_at_most_the_requested_number_and_at_least_one`
- `an_empty_catalogue_gives_an_empty_list`
- `returns_released_well_rated_films_most_popular_first`

### UNIT-07.9 — `crates/catalog/tests/release_dates.rs` (3)

- `release_dates_in_one_call`
- `unknown_and_dateless_films_left_out`
- `over_1000_ids_is_validation`

### UNIT-07.10 — `crates/catalog/tests/release_reminders.rs` (4)

- `a_second_run_on_the_same_day_announces_nothing`
- `a_film_is_announced_once_even_if_released_again`
- `announces_each_film_released_today`
- `a_moved_date_is_announced_on_the_new_day`

### UNIT-07.11 — `crates/catalog/tests/search_load.rs` (1)

- `slow_searches_leave_connections_for_everything_else`

### UNIT-07.12 — `crates/catalog/tests/summaries.rs` (4)

- `a_film_whose_details_were_removed_keeps_its_list_data`
- `returns_list_data_and_the_stored_details`
- `reading_summaries_is_not_a_page_view`
- `leaves_out_unknown_ids_and_merges_repeated_ones`

### UNIT-07.13 — `crates/catalog/tests/upcoming_cleanup.rs` (7)

- `deletes_an_unreleased_film_after_seven_days_off_the_list`
- `cleanup_keeps_a_person_who_still_has_person_films`
- `after_the_release_waits_thirty_days_then_deletes_or_keeps_by_votes`
- `a_film_someone_uses_is_kept_until_nobody_does`
- `never_deletes_a_listed_film_or_one_it_did_not_add`
- `upcoming_cleanup_still_deletes_a_film_with_person_films`
- `deletes_its_details_and_the_people_left_without_credits`

### UNIT-07.14 — `crates/catalog/tests/upcoming_list.rs` (9)

- `bad_parameters_are_validation_errors`
- `a_tracked_film_off_the_list_is_not_shown`
- `filters_by_genre`
- `films_without_a_poster_come_after_all_the_others`
- `turkish_dated_film_comes_first_on_its_day_even_when_less_popular`
- `lists_films_from_today_on_nearest_first`
- `turkish_dates_come_first_within_a_month`
- `pages_hold_twenty_films`
- `upcoming_genres_are_those_of_the_listed_films`

### UNIT-07.15 — `crates/catalog/tests/upcoming_schema.rs` (5)

- `the_listed_films_have_an_index`
- `a_film_is_tracked_once`
- `deleting_a_film_removes_its_upcoming_and_reminder_rows`
- `a_film_gets_at_most_one_reminder`
- `upcoming_and_reminder_rows_need_a_catalog_film`

### UNIT-07.16 — `crates/catalog/tests/upcoming_sync.rs` (11)

- `a_failed_film_is_skipped`
- `a_film_it_did_not_add_is_tracked_until_its_date_has_passed`
- `a_failed_list_keeps_the_previous_one`
- `a_film_already_in_the_catalogue_is_not_marked_added`
- `a_film_that_left_the_list_stays_tracked_and_follows_a_moved_date`
- `refused_text_never_replaces_the_stored_one_and_unlists_the_film`
- `a_film_with_refused_text_is_neither_listed_nor_stored`
- `lists_turkish_releases_and_the_world_top_each_once`
- `saves_the_list_in_id_order_so_parallel_writers_do_not_deadlock`
- `the_service_runs_the_sync_once_a_day`
- `takes_at_most_fifty_films_of_each_list`

## CMP-08 — Realtime

### UNIT-08.1 — `crates/realtime/src/lib.rs` (1)

- `envelope_uses_type_and_data_keys`

### UNIT-08.2 — `crates/realtime/tests/hub.rs` (20)

- `a_connection_that_is_never_activated_closes_nobody`
- `a_closed_connection_frees_its_place`
- `a_client_that_does_not_keep_up_is_dropped_without_slowing_the_others`
- `a_connection_opened_later_gets_rooms_only_through_subscribe`
- `a_dropped_connection_is_unregistered`
- `a_member_who_left_a_room_stops_receiving_it_at_once`
- `a_revoked_session_of_another_user_is_ignored`
- `a_room_topic_can_leave_some_users_out`
- `a_room_topic_reaches_only_the_connections_that_joined_it`
- `a_sixth_connection_closes_the_oldest_one_of_that_user`
- `a_suspended_user_loses_every_connection`
- `activating_counts_only_the_users_other_connections`
- `a_user_topic_reaches_every_connection_of_that_user_and_nobody_else`
- `a_waiting_pump_receives_frames_and_then_the_close`
- `domain_events_close_the_right_connections`
- `ending_a_session_closes_only_the_sockets_opened_from_it`
- `joining_a_room_subscribes_every_open_connection_of_the_user`
- `dropping_every_connection_ends_each_stream_without_a_close_reason`
- `publishing_to_a_user_without_connections_delivers_nothing`
- `leaving_one_room_keeps_the_others_and_the_user_topic`

## CMP-09 — Profile

### UNIT-09.1 — `crates/profile/src/domain.rs` (24)

- `a_display_name_has_1_to_50_characters_and_a_bio_at_most_300`
- `a_film_cannot_be_a_favorite_twice`
- `a_month_filter_needs_a_year_and_a_month_from_1_to_12`
- `a_profile_snapshot_names_each_part_and_what_is_missing`
- `a_reorder_holds_every_film_of_the_list_once`
- `a_review_is_trimmed_and_holds_1_to_5000_characters`
- `a_review_shows_its_viewing_only_with_the_authors_diary`
- `a_watch_date_is_written_as_year_month_day`
- `check_list_films_refuses_duplicates_and_501`
- `distinct_users_drop_repeats_and_keep_the_bound`
- `five_films_are_too_many`
- `a_blank_display_name_is_none`
- `list_texts_are_trimmed_and_bounded`
- `move_film_out_of_range`
- `move_film_to_first_last_and_middle`
- `one_row_more_than_a_page_means_another_page_follows`
- `every_half_star_from_half_to_five_is_a_rating`
- `pages_run_from_one_to_the_last_page`
- `the_average_is_in_stars_with_two_decimals`
- `shelves_sort_by_watch_date_unless_told_otherwise`
- `up_to_four_different_films_are_valid`
- `the_review_window_covers_the_last_page_and_one_more`
- `values_outside_the_range_or_between_half_stars_are_refused`
- `watchlist_view_filters_and_sorts_by_release`

### UNIT-09.2 — `crates/profile/src/domain/photo.rs` (16)

- `a_cleaned_jpeg_keeps_its_jfif_header_and_scan_data`
- `a_broken_or_cut_off_file_is_refused`
- `a_cleaned_webp_has_a_correct_riff_size_and_no_exif_flag`
- `a_jpeg_scan_without_its_end_is_refused`
- `a_photo_larger_than_the_limit_or_empty_is_refused`
- `a_short_jpeg_frame_header_is_refused`
- `a_webp_frame_must_match_its_canvas`
- `animated_images_are_refused_for_now`
- `data_after_the_end_of_a_jpeg_is_removed`
- `each_format_is_known_by_its_bytes_with_its_size_and_without_metadata`
- `only_an_icc_profile_app2_is_kept`
- `segments_between_scans_are_cleaned_too`
- `segments_decoders_do_not_need_are_removed`
- `other_types_are_refused_whatever_their_name`
- `a_second_jpeg_frame_header_is_refused`
- `a_file_over_5_mb_is_refused`

### UNIT-09.3 — `crates/profile/src/domain/stats.rs` (8)

- `a_rewatch_adds_a_viewing_and_its_time_but_not_a_film`
- `an_empty_year_counts_zero`
- `genres_and_directors_rank_by_films_then_name_and_are_bounded`
- `the_rating_distribution_counts_films_by_current_rating`
- `months_outside_one_to_twelve_are_ignored`
- `top_rated_orders_by_rating_then_latest_watch`
- `unknown_runtimes_are_counted_apart`
- `years_outside_the_date_format_are_refused`

### UNIT-09.4 — `crates/profile/src/photos/s3.rs` (4)

- `a_list_page_gives_keys_dates_and_the_next_token`
- `dates_are_basic_iso_8601_in_utc`
- `paths_and_queries_are_encoded_the_s3_way`
- `signs_the_aws_get_object_example`

### UNIT-09.5 — `crates/profile/tests/about.rs` (12)

- `a_hidden_profile_and_its_texts_are_not_found`
- `a_moderators_removal_clears_name_bio_and_photo_and_an_admin_restores_them`
- `a_bio_without_a_display_name_is_saved`
- `a_display_name_and_bio_show_in_the_lobby_for_visitors`
- `a_restore_fills_each_empty_field_and_refuses_when_nothing_is_kept`
- `a_restore_keeps_what_the_user_set_since`
- `clearing_both_removes_the_row`
- `deleting_the_account_removes_the_texts`
- `names_up_to_50_and_bios_up_to_300_characters_are_saved`
- `the_filter_checks_the_name_and_the_bio_as_the_profile`
- `the_filter_screens_only_the_bio_when_no_name`
- `texts_blocked_by_the_filter_store_nothing`

### UNIT-09.6 — `crates/profile/tests/counts.rs` (1)

- `counts_its_own_records`

### UNIT-09.7 — `crates/profile/tests/diary.rs` (34)

- `a_back_dated_log_keeps_the_rating_of_a_newer_viewing`
- `a_date_up_to_tomorrow_is_accepted_and_a_later_one_is_refused`
- `a_film_that_is_not_released_yet_is_refused`
- `a_deleted_entry_comes_back_with_its_id_and_review`
- `a_month_needs_a_year_and_must_exist`
- `a_log_without_a_rating_keeps_the_current_rating`
- `a_logged_film_is_in_the_diary_with_its_details`
- `a_malformed_date_is_refused`
- `a_rating_in_a_log_becomes_the_current_rating`
- `a_removed_review_stays_removed_after_restore`
- `a_refused_log_changes_nothing`
- `a_review_removed_while_in_the_trash_stays_removed_after_restore`
- `an_edit_follows_the_same_rules_as_a_log`
- `an_entry_can_be_edited_by_its_owner`
- `an_entry_can_be_deleted_and_the_current_rating_stays`
- `a_user_logs_at_most_200_films_a_day`
- `another_users_or_a_missing_entry_is_not_found`
- `diary_months_follow_the_diary_level_not_the_stats_level`
- `deleted_entries_still_count_toward_the_daily_cap`
- `diary_months_count_entries_per_month`
- `each_user_has_their_own_diary`
- `editing_an_older_viewing_keeps_the_rating_of_a_newer_one`
- `diary_total_follows_the_month_filter`
- `diary_total_counts_every_page`
- `film_state_counts_viewings_and_names_the_latest_entry`
- `logging_a_film_takes_it_off_the_watchlist`
- `moving_a_viewing_to_the_newest_date_makes_its_rating_current`
- `editing_the_newest_rated_viewing_changes_the_current_rating`
- `purge_forgets_old_trash_only`
- `restore_after_the_window_is_not_found`
- `the_diary_can_be_filtered_by_year_and_month`
- `restoring_another_users_entry_is_not_found`
- `the_diary_shows_the_newest_viewing_first`
- `two_deletes_at_once_give_one_success_and_one_not_found`

### UNIT-09.8 — `crates/profile/tests/favorite_film_keys.rs` (2)

- `a_film_without_user_data_can_still_be_deleted`
- `a_favorite_film_cannot_be_deleted`

### UNIT-09.9 — `crates/profile/tests/favorites.rs` (13)

- `a_favorite_for_a_user_without_an_account_is_refused`
- `a_fifth_favorite_is_refused_and_the_old_list_is_kept`
- `a_film_outside_the_catalogue_is_not_found_and_the_old_list_is_kept`
- `a_new_order_replaces_the_old_one`
- `a_new_user_has_no_favorites`
- `a_removed_favorite_disappears_and_the_others_keep_their_order`
- `an_empty_list_removes_every_favorite`
- `deleting_an_account_removes_its_favorites`
- `each_user_has_their_own_favorites`
- `four_favorites_are_kept_in_the_chosen_order`
- `the_limit_of_four_lives_in_the_code_not_in_the_table`
- `saving_twice_at_the_same_moment_keeps_one_whole_list`
- `the_same_film_twice_is_refused`

### UNIT-09.10 — `crates/profile/tests/film_keys.rs` (4)

- `a_film_without_user_data_can_still_be_deleted`
- `a_film_on_a_watchlist_cannot_be_deleted`
- `a_rated_film_cannot_be_deleted`
- `a_logged_film_cannot_be_deleted`

### UNIT-09.11 — `crates/profile/tests/film_reviews.rs` (23)

- `a_film_without_ratings_has_no_average`
- `a_public_author_with_many_reviews_takes_one_slot`
- `a_private_diary_hides_the_viewing_of_a_public_review`
- `a_private_author_with_many_reviews_leaves_other_reviews_reachable`
- `a_review_shows_its_viewing_when_the_diary_is_visible`
- `a_removed_review_is_missing`
- `a_single_private_raters_rating_is_the_average`
- `a_single_raters_rating_is_the_average_for_every_viewer`
- `a_suspended_raters_rating_is_not_in_the_distribution`
- `a_suspended_authors_reviews_are_missing`
- `a_suspended_author_with_many_reviews_leaves_other_reviews_reachable`
- `a_suspended_raters_rating_does_not_count`
- `an_unknown_film_is_not_found`
- `distribution_has_ten_buckets_and_sums_to_the_count`
- `private_reviews_are_missing_for_visitors`
- `hidden_reviews_leave_no_holes_in_the_pages`
- `reviews_carry_the_author_id_and_tick`
- `reviews_carry_the_photo_version_only_of_a_visible_profile`
- `reviews_come_in_pages_of_thirty`
- `reviews_come_newest_first_with_author_rating_and_spoiler_mark`
- `the_author_sees_the_viewing_of_their_own_review`
- `reviews_of_a_blocked_user_are_missing`
- `the_average_matches_the_current_ratings`

### UNIT-09.12 — `crates/profile/tests/lists.rs` (21)

- `a_hidden_owners_lists_are_not_found`
- `a_hidden_lists_owner_is_not_revealed`
- `a_film_is_on_a_list_once_and_must_exist`
- `a_list_is_created_filled_reordered_and_shown`
- `a_listed_film_stays_and_a_deleted_account_takes_its_lists`
- `a_reorder_must_hold_the_lists_films_exactly`
- `a_moderator_reads_and_removes_a_list`
- `adding_or_moving_a_film_updates_the_list_time`
- `an_unknown_film_leaves_the_list_unchanged`
- `bad_or_blocked_texts_store_nothing`
- `film_state_lists_the_callers_lists_that_hold_it`
- `list_cards_name_the_directors_in_credit_order`
- `list_names_its_owner_with_display_name_and_photo`
- `list_title_finds_a_removed_list`
- `lists_total_counts_every_page`
- `lists_and_their_films_are_limited`
- `replacing_a_removed_list_is_a_conflict`
- `only_the_owner_changes_a_list`
- `moving_one_film_keeps_the_others_in_order`
- `replacing_adds_removes_and_orders_at_once`
- `replacing_another_users_list_is_not_found`

### UNIT-09.13 — `crates/profile/tests/photo.rs` (15)

- `a_new_photo_replaces_the_old_one_and_its_file`
- `a_matches_only_photo_is_given_to_a_match`
- `a_removed_photo_gives_the_default_image_back`
- `a_refused_upload_keeps_the_old_photo`
- `photo_versions_leave_out_a_suspended_owner`
- `photo_versions_leave_out_a_private_profile_for_a_stranger_and_an_anonymous_viewer`
- `concurrent_uploads_are_capped`
- `an_uploaded_photo_shows_in_the_lobby_without_its_metadata`
- `photo_versions_refuse_more_than_200_users`
- `photo_versions_match_the_lobby_version`
- `photo_versions_leave_out_blocked_users_in_both_directions`
- `photo_versions_leave_out_users_without_a_photo`
- `the_clean_up_removes_files_no_profile_names`
- `the_photo_of_a_hidden_or_unknown_cinema_is_not_found`
- `uploads_are_limited_per_hour`

### UNIT-09.14 — `crates/profile/tests/photo_s3.rs` (6)

- `debug_hides_both_keys`
- `delete_accepts_204_and_404_but_not_errors`
- `listing_follows_pages_and_keeps_only_old_keys`
- `get_gives_the_bytes_none_when_missing_and_fails_on_errors`
- `put_sends_a_signed_path_style_request`
- `a_profile_photo_goes_through_the_bucket`

### UNIT-09.15 — `crates/profile/tests/profile_cards.rs` (6)

- `a_private_profile_gives_staff_no_card`
- `cards_have_display_name_and_photo_version`
- `cards_agree_with_display_names_and_photo_versions`
- `a_blocked_users_card_is_left_out`
- `more_than_100_ids_is_internal`
- `users_without_profile_are_left_out`

### UNIT-09.16 — `crates/profile/tests/ratings.rs` (14)

- `a_rating_outside_the_range_or_between_half_stars_is_refused`
- `a_film_that_is_not_released_yet_is_refused`
- `a_rating_is_saved_and_read_back`
- `a_new_rating_replaces_the_older_one`
- `a_removed_rating_is_gone_and_removing_again_is_harmless`
- `a_refused_rating_keeps_the_older_one`
- `all_ratings_are_grouped_by_user`
- `every_half_star_value_is_accepted`
- `nothing_is_published_when_nothing_changed`
- `ratings_of_no_users_is_empty`
- `ratings_of_returns_only_the_asked_users`
- `rating_a_film_that_is_not_in_the_catalogue_is_not_found`
- `setting_and_removing_a_rating_publishes_rating_logged`
- `removing_a_rating_does_not_touch_other_users_or_films`

### UNIT-09.17 — `crates/profile/tests/reviews.rs` (10)

- `a_review_is_written_trimmed_and_replaced`
- `a_removed_review_stays_removed_after_the_author_deletes_it`
- `a_visitor_sees_the_review_with_its_spoiler_mark`
- `a_moderator_reads_and_removes_a_review`
- `deleting_the_entry_deletes_its_review`
- `review_film_finds_a_removed_review`
- `empty_too_long_or_blocked_reviews_store_nothing`
- `only_the_author_writes_or_deletes_a_review`
- `staff_get_the_snapshot_of_a_private_or_blocked_review`
- `the_snapshot_follows_the_privacy_check`

### UNIT-09.18 — `crates/profile/tests/shelves.rs` (9)

- `hidden_shelves_and_bad_filters_are_refused`
- `each_watched_film_is_on_the_shelves_once_newest_watch_first`
- `a_year_filter_keeps_the_films_watched_that_year`
- `every_sort_pages_by_thirty`
- `shelves_sort_by_release_year_with_unknown_years_last`
- `shelves_total_counts_a_rewatch_once`
- `shelves_sort_by_rating_with_unrated_films_last`
- `shelves_total_counts_every_page`
- `the_release_sort_reads_at_most_3000_films`

### UNIT-09.19 — `crates/profile/tests/sources.rs` (3)

- `unknown_review_has_no_context`
- `review_context_for_a_removed_review`
- `review_context_has_film_rating_spoiler`

### UNIT-09.20 — `crates/profile/tests/stats.rs` (11)

- `an_unknown_username_is_not_found`
- `a_year_without_viewings_counts_zero`
- `a_suspended_owner_is_not_found_except_by_themselves`
- `edits_deletes_and_rating_changes_update_the_statistics`
- `only_years_a_watch_date_can_have_are_accepted`
- `private_statistics_are_not_found_for_visitors`
- `every_figure_matches_the_hand_calculated_value`
- `statistics_are_not_found_across_a_block`
- `top_rated_is_null_when_the_diary_is_hidden`
- `unrated_films_are_not_top_rated`
- `statistics_read_at_most_3000_films_of_a_year`

### UNIT-09.21 — `crates/profile/tests/user_keys.rs` (3)

- `a_row_for_a_user_without_an_account_is_refused`
- `deleting_an_account_removes_its_ratings_watchlist_and_diary`
- `account_deletion_removes_the_trash`

### UNIT-09.22 — `crates/profile/tests/verified.rs` (4)

- `a_pending_application_gives_no_tick`
- `a_revoked_tick_has_no_account_type`
- `the_lobby_shows_the_tick_of_a_verified_account_to_every_visitor`
- `lobby_names_the_account_type_of_a_verified_owner`

### UNIT-09.23 — `crates/profile/tests/visiting.rs` (16)

- `a_visited_watchlist_is_newest_first`
- `a_visited_diary_has_film_cards_newest_first_and_is_filtered`
- `a_blocked_viewer_cannot_open_an_entry`
- `a_hidden_owner_is_not_found_except_by_themselves`
- `an_entry_hides_its_review_when_reviews_are_private`
- `an_entry_of_a_private_diary_is_not_found`
- `an_unknown_username_is_not_found_in_every_section`
- `display_names_leave_out_hidden_profiles`
- `display_names_refuse_more_than_200_users`
- `lobby_counts_are_null_for_hidden_sections`
- `lists_come_in_pages_of_thirty`
- `lobby_counts_count_distinct_films_and_skip_removed`
- `lobby_sections_follow_each_privacy_level`
- `the_film_state_is_the_callers_rating_watchlist_mark_and_log`
- `the_lobby_shows_the_username_and_favorite_cards_in_order`
- `writes_are_limited_per_user`

### UNIT-09.24 — `crates/profile/tests/watched.rs` (5)

- `watched_among_keeps_the_films_asked_for_that_the_user_watched`
- `watched_films_are_the_rated_and_the_logged_ones`
- `unknown_films_answer_empty_states`
- `film_states_answer_each_requested_film_once_in_order`
- `watched_means_rated_or_logged`

### UNIT-09.25 — `crates/profile/tests/watchlist.rs` (14)

- `a_bad_watchlist_sort_is_refused`
- `a_new_user_has_an_empty_watchlist`
- `a_private_watchlist_stays_hidden_with_filters`
- `a_removed_film_is_gone_and_removing_again_is_harmless`
- `a_film_outside_the_catalogue_is_not_found`
- `is_on_watchlist_tells_whether_a_film_was_added`
- `adding_a_film_again_keeps_it_once_in_its_place`
- `added_films_are_listed_newest_first`
- `each_user_has_their_own_watchlist`
- `unreleased_keeps_only_films_after_today_in_istanbul`
- `release_sort_puts_undated_last`
- `watchers_lists_who_waits_for_each_of_the_given_films`
- `watchlist_cards_carry_the_turkish_release_date_when_known`
- `watchlist_total_counts_every_page`

## CMP-10 — Moderation

### UNIT-10.1 — `crates/moderation/src/domain.rs` (44)

- `a_dismissal_needs_nothing_and_a_removal_needs_a_reason`
- `a_block_wins_over_a_flag`
- `a_block_word_blocks_in_any_case`
- `a_backslash_cannot_hide_a_blocked_host`
- `a_domain_that_only_ends_with_the_same_letters_is_not_blocked`
- `a_domain_is_entered_without_scheme_path_or_port`
- `a_flag_word_flags`
- `a_link_field_must_be_https_with_a_host`
- `a_host_matches_its_domain_and_subdomains_only`
- `a_host_is_not_cut_at_a_character_the_browser_ignores_or_maps`
- `a_link_inside_a_token_is_still_checked`
- `a_link_field_cannot_hide_a_blocked_host`
- `a_link_field_refuses_a_user_part`
- `a_link_to_a_blocked_domain_or_its_subdomain_is_blocked`
- `a_phrase_matches_consecutive_words_in_any_case_and_punctuation`
- `a_reason_message_never_repeats_the_matched_word`
- `a_phrase_of_four_words_and_a_turkish_phrase_match`
- `a_suspension_needs_a_reason_and_1_to_30_days`
- `a_text_without_links_has_no_hosts`
- `a_link_whose_host_is_not_a_valid_name_is_refused`
- `a_time_or_a_label_with_a_colon_is_not_a_link`
- `a_unicode_spelling_of_a_blocked_host_is_compared_as_the_browser_opens_it`
- `an_entry_is_one_to_four_words_of_at_most_60_characters`
- `an_entry_key_lowers_the_lists_way`
- `an_entry_of_only_common_or_very_short_words_is_refused`
- `an_encoded_host_is_compared_as_the_browser_opens_it`
- `an_https_link_glued_to_a_label_or_markdown_is_allowed`
- `a_scheme_word_inside_another_word_is_not_a_link`
- `an_https_link_to_another_domain_is_allowed`
- `clean_text_is_allowed`
- `an_idn_blocked_as_punycode_is_blocked_in_its_unicode_spelling`
- `content_kinds_use_snake_case_names`
- `details_are_trimmed_empty_is_none_and_501_characters_are_refused`
- `distinct_keeps_the_first_arrival_order`
- `flag_only_mode_turns_every_block_into_a_flag`
- `dotless_and_dotted_i_stay_different_in_lower_case`
- `names_round_trip_and_match_json`
- `link_hosts_reads_every_link_of_a_text_like_the_link_rule`
- `link_hosts_keeps_the_ascii_form_of_a_host`
- `turkish_capitals_match_both_ways`
- `links_without_https_are_blocked`
- `only_whole_words_match`
- `the_links_only_check_ignores_words`
- `word_list_entries_are_lower_cased_like_the_text`

### UNIT-10.2 — `crates/moderation/tests/contract.rs` (10)

- `a_link_field_must_use_https`
- `a_text_check_refuses_only_blocked_text_and_follows_list_changes`
- `a_kind_without_a_source_is_an_internal_error`
- `blocked_text_is_refused_with_a_validation_reason`
- `a_report_comment_follows_the_link_rule`
- `a_report_comment_is_at_most_500_characters`
- `clean_text_passes_the_screen`
- `a_user_can_report_content_they_can_see`
- `reporting_content_the_reporter_cannot_see_is_not_found`
- `reporting_ones_own_content_is_refused`

### UNIT-10.3 — `crates/moderation/tests/counts.rs` (1)

- `counts_its_own_records`

### UNIT-10.4 — `crates/moderation/tests/decisions.rs` (23)

- `a_deleted_moderators_decision_keeps_the_name`
- `a_failed_restore_leaves_the_removal_to_restore_again`
- `a_moderator_does_not_decide_about_their_own_content`
- `a_dismiss_during_a_removal_waits_and_loses`
- `a_moderator_suspends_the_author_for_at_most_30_days`
- `a_refused_second_decision_tells_nobody_again`
- `a_refused_decision_does_not_count_against_the_limit`
- `a_new_report_after_a_decision_opens_a_new_item`
- `a_removal_needs_a_reason_and_short_details`
- `a_second_decision_suspends_nobody_again`
- `a_second_decision_is_a_conflict_that_names_the_first`
- `a_staff_member_makes_at_most_100_decisions_an_hour`
- `a_staff_reporter_does_not_decide_the_item`
- `an_author_already_suspended_is_a_conflict_and_the_item_stays_open`
- `an_admin_restores_a_removal_once`
- `an_item_only_the_filter_flagged_tells_no_reporter`
- `an_author_who_deleted_their_account_cannot_be_suspended`
- `dismissing_closes_the_item_and_keeps_the_content`
- `an_older_removal_is_restored_only_after_the_newer_one`
- `only_staff_decide_and_an_unknown_item_is_not_found`
- `every_live_reporter_is_told_once_and_a_deleted_one_is_left_out`
- `removing_hides_the_content_and_tells_the_author`
- `staff_and_oneself_are_not_suspended_and_nothing_is_decided`

### UNIT-10.5 — `crates/moderation/tests/history.rs` (10)

- `a_users_history_comes_in_pages_of_50`
- `a_reporter_sees_only_their_own_reports`
- `a_reporter_sees_reviewed_but_not_the_decision`
- `a_content_history_shows_every_item_with_its_decision`
- `an_unknown_user_has_no_history`
- `content_without_items_has_an_empty_history`
- `a_users_history_lists_decisions_on_their_content_newest_first`
- `history_page_names_the_user_with_no_decisions`
- `only_staff_read_the_histories`
- `history_user_counts_all_removals`

### UNIT-10.6 — `crates/moderation/tests/linked_content.rs` (13)

- `a_domain_with_nothing_linking_to_it_finishes_at_once`
- `a_private_text_is_refused_when_blocked_but_never_queued_or_indexed`
- `a_domain_with_more_matches_than_one_run_takes_goes_on_in_the_next_run`
- `a_second_run_does_not_queue_the_same_content_again`
- `a_restored_content_is_found_by_a_later_scan`
- `a_subdomain_is_found_and_other_domains_are_not`
- `a_stored_link_is_queued_once_its_domain_is_blocked`
- `a_text_without_links_is_not_indexed`
- `a_text_edited_without_the_link_is_not_queued`
- `deleted_content_is_not_queued_and_leaves_the_index`
- `blocking_a_domain_again_scans_again`
- `removed_content_is_not_queued_again`
- `the_scan_leaves_a_private_conversation_alone`

### UNIT-10.7 — `crates/moderation/tests/pool.rs` (2)

- `a_removal_needs_no_second_connection` — **not run** (marked `#[ignore]`)
- `a_restore_needs_no_second_connection`

### UNIT-10.8 — `crates/moderation/tests/queue.rs` (32)

- `a_clean_or_blocked_text_adds_nothing`
- `a_flag_and_two_reports_on_one_target_form_one_item`
- `a_later_signal_moves_the_text_and_its_author_together`
- `a_private_authors_card_has_no_display_name`
- `a_report_after_a_decision_opens_a_new_item`
- `a_reporter_is_limited_per_hour`
- `an_unknown_item_is_not_found`
- `a_source_without_context_gives_none`
- `an_edit_does_not_replace_what_an_earlier_report_saw`
- `author_card_null_after_account_deletion`
- `closed_item_skips_the_context_call`
- `context_maps_a_nights_room_time_and_people`
- `context_maps_a_review_with_half_star_rating`
- `deleted_reporters_and_authors_keep_their_names`
- `context_maps_the_fake_sources_window`
- `filter_reason_filters`
- `filters_combine_with_kind`
- `item_detail_has_author_card`
- `moderator_author_shows_role_moderator`
- `queue_rows_take_room_and_diary_entry_from_the_fake_source`
- `only_moderators_and_admins_read_the_queue`
- `report_reason_filters`
- `source_filter_lists_only_flagged_items`
- `removals_leave_out_the_item_itself`
- `source_reports_lists_only_reported_items`
- `source_spoiler_marks`
- `staff_never_see_items_about_their_own_content`
- `the_detail_shows_reporters_comments_and_flags`
- `the_oldest_item_comes_first_and_the_kind_filter_works`
- `the_queue_comes_in_pages`
- `the_same_reporter_twice_counts_once`
- `total_counts_all_pages_and_ignores_after`

### UNIT-10.9 — `crates/moderation/tests/restore_dropped.rs` (2)

- `a_dropped_restore_still_brings_the_content_back`
- `a_dropped_restore_that_fails_takes_its_mark_back`

### UNIT-10.10 — `crates/moderation/tests/spoiler_marks.rs` (7)

- `a_room_moderator_who_deleted_the_account_keeps_their_name_on_the_mark`
- `closing_an_item_with_marks_resets_the_count`
- `marks_below_the_threshold_open_nothing`
- `an_item_closed_without_marks_does_not_reset_the_count`
- `reached_marks_open_one_user_item_with_the_marks`
- `the_whole_set_replaces_the_marks_of_the_open_item`
- `marks_join_an_open_profile_item_and_keep_its_copy`

### UNIT-10.11 — `crates/moderation/tests/word_lists.rs` (15)

- `a_common_entry_from_before_the_guard_is_not_changed`
- `a_list_change_keeps_the_name_after_the_account_is_deleted`
- `a_match_names_the_entry_that_decides`
- `a_blocked_domain_and_its_subdomains_are_refused_at_once`
- `a_flag_names_the_matched_entry_and_keeps_it_after_the_list_changes`
- `a_list_holds_at_most_2000_entries`
- `a_new_service_loads_the_stored_lists_and_mode`
- `a_word_already_on_the_list_in_another_case_is_a_conflict`
- `a_word_can_change_its_action_and_be_removed`
- `an_added_word_applies_to_new_content_at_once`
- `an_older_flag_names_no_entry`
- `every_list_change_is_recorded_with_who_made_it`
- `the_list_comes_newest_first_with_who_added_each_entry`
- `users_neither_read_nor_change_the_lists`
- `only_an_admin_turns_flag_only_mode_on_and_then_nothing_is_refused`

## CMP-11 — Recommender

### UNIT-11.1 — `crates/recommender/src/domain/baseline.rs` (5)

- `an_empty_matrix_has_a_zero_baseline`
- `a_generous_user_gets_a_positive_bias_shrunk_by_their_few_ratings`
- `a_film_with_one_rating_is_shrunk_towards_zero`
- `without_shrinking_the_film_bias_is_the_distance_from_the_mean`
- `a_film_everyone_rates_high_gets_a_positive_bias_and_a_low_one_a_negative_bias`

### UNIT-11.2 — `crates/recommender/src/domain/evaluation.rs` (5)

- `mae_of_perfect_predictions_is_zero`
- `unknown_users_and_films_are_not_predicted`
- `the_model_beats_the_user_mean_baseline`
- `a_large_neighborhood_does_not_break_predictions`
- `predictions_stay_on_the_rating_scale`

### UNIT-11.3 — `crates/recommender/src/domain/favorites.rs` (5)

- `agreement_counts_films_within_one_star`
- `loved_unseen_is_empty_when_nothing_qualifies`
- `loved_unseen_skips_watched_and_low_rated_films`
- `shared_favorites_need_a_high_rating_from_both`
- `shared_favorites_ties_are_ordered_by_film_id`

### UNIT-11.4 — `crates/recommender/src/domain/matrix.rs` (4)

- `empty_cells_stay_empty`
- `layout_is_sorted_by_id`
- `means_use_rated_cells_only`
- `normalization_subtracts_the_baseline_and_leaves_unrated_films_at_zero`

### UNIT-11.5 — `crates/recommender/src/domain/recommend.rs` (17)

- `a_group_of_one_taste_gets_its_films_first`
- `also_liked_ignores_low_ratings`
- `also_liked_counts_users_who_liked_both`
- `also_liked_is_empty_without_ratings`
- `also_liked_needs_min_film_raters_users`
- `also_liked_stops_at_the_length_and_breaks_ties_by_id`
- `group_score_puts_the_floor_before_the_mean`
- `leaves_out_films_with_too_few_raters`
- `group_scores_follow_the_ranking_and_skip_unknown_films`
- `group_ranking_leaves_out_skipped_films_and_stops_at_the_length`
- `the_anchor_does_not_depend_on_the_order_of_the_candidates`
- `the_anchor_of_the_day_turns_through_every_candidate`
- `ties_go_to_the_lower_film_id`
- `without_a_candidate_there_is_no_anchor`
- `leaves_out_watched_films_the_user_did_not_rate`
- `lists_unwatched_films_by_predicted_rating`
- `stops_at_the_length`

### UNIT-11.6 — `crates/recommender/src/domain/relation.rs` (5)

- `a_match_wins_over_everything_else`
- `a_recently_declined_request_still_shows_as_sent`
- `a_request_the_viewer_declined_leaves_them_free_to_ask`
- `a_request_to_the_viewer_shows_as_received`
- `after_the_waiting_time_the_sender_may_ask_again`

### UNIT-11.7 — `crates/recommender/src/domain/rsvd.rs` (6)

- `a_matrix_of_zeros_has_zero_singular_values_and_no_nan`
- `an_empty_matrix_gives_an_empty_result`
- `a_small_matrix_is_decomposed_exactly`
- `singular_values_are_sorted_and_vectors_are_orthonormal`
- `the_same_matrix_gives_the_same_result`
- `a_larger_matrix_is_approximated_closely`

### UNIT-11.8 — `crates/recommender/src/domain/similarity.rs` (3)

- `identical_tastes_are_fully_similar`
- `no_common_films_means_no_similarity`
- `only_common_films_count`

### UNIT-11.9 — `crates/recommender/src/domain/sparse.rs` (3)

- `a_matrix_without_rows_multiplies_to_nothing`
- `empty_rows_and_cells_are_zero`
- `products_match_the_dense_matrix`

### UNIT-11.10 — `crates/recommender/src/domain/taste.rs` (19)

- `a_film_space_from_the_saved_model_folds_in_like_the_model`
- `a_new_user_gets_twins_from_their_own_taste_group`
- `a_prediction_from_new_ratings_needs_no_refit`
- `a_user_is_never_their_own_twin`
- `a_user_under_the_rating_threshold_gets_no_vector`
- `a_user_with_too_few_ratings_gets_no_list`
- `an_unknown_user_gets_no_list`
- `films_unknown_to_the_model_are_ignored`
- `fold_in_of_unchanged_ratings_equals_the_fitted_vector`
- `full_rank_reconstruction_gives_back_the_normalized_matrix`
- `k_is_clamped_to_the_matrix_size`
- `new_ratings_move_the_vector_without_a_refit`
- `opposite_taste_is_not_a_twin`
- `the_list_is_cut_at_its_maximum_length`
- `a_film_space_from_the_saved_model_predicts_like_the_model`
- `the_test_club_fits_the_rating_threshold`
- `twin_scores_match_a_full_svd_on_a_small_matrix`
- `users_with_too_few_ratings_are_not_listed`
- `the_saved_model_keeps_each_films_rater_count`

### UNIT-11.11 — `crates/recommender/src/domain/twin_index.rs` (13)

- `a_match_under_ten_percent_is_not_a_twin`
- `a_score_is_the_same_from_both_sides`
- `a_user_under_the_rating_threshold_is_neither_listed_nor_served`
- `a_vector_from_outside_the_index_finds_the_same_twins`
- `confidence_lowers_scores_of_users_with_few_ratings`
- `every_listed_score_shows_as_at_least_ten_percent`
- `falling_under_the_threshold_removes_the_user`
- `no_shared_or_opposite_taste_is_not_a_twin`
- `lists_equal_the_models_lists`
- `pair_score_is_none_for_unlisted_users`
- `pair_score_is_symmetric_and_equals_the_list_score`
- `skipped_users_are_left_out_and_the_list_is_filled_from_the_next_best`
- `upsert_moves_a_user_and_remove_takes_them_out`

### UNIT-11.12 — `crates/recommender/src/domain/visibility.rs` (4)

- `a_blocked_user_who_also_opted_out_stays_hidden_from_existing_ones`
- `discovery_hides_blocked_and_opted_out_users`
- `existing_requests_and_matches_hide_only_blocked_users`
- `the_viewers_own_opt_out_hides_nobody_from_them`

### UNIT-11.13 — `crates/recommender/src/jobs.rs` (13)

- `a_failed_run_keeps_the_missed_events_note`
- `a_failed_run_keeps_the_model_and_the_marks`
- `a_logged_rating_changes_the_lists_at_once`
- `a_fold_in_racing_a_refit_is_redone_on_the_new_model`
- `a_rating_logged_during_a_refit_is_folded_in_after_it`
- `a_new_instance_answers_from_the_stored_model`
- `a_user_without_ratings_leaves_every_list`
- `a_rating_whose_event_was_dropped_is_in_the_next_due_refit`
- `only_rating_events_mark_a_user`
- `the_first_run_fits_and_runs_without_changes_do_nothing`
- `lists_are_answered_whole_from_the_old_model_during_a_refit`
- `the_model_is_refitted_hourly_and_only_after_a_change`
- `twin_lists_come_from_the_fitted_model`

### UNIT-11.14 — `crates/recommender/src/service/match_views.rs` (2)

- `match_percent_is_a_whole_number_from_1_to_100`
- `the_floor_shows_as_ten_percent`

### UNIT-11.15 — `crates/recommender/src/store.rs` (8)

- `a_declined_request_creates_no_match_and_cannot_be_approved`
- `a_match_exists_only_after_approval`
- `a_matched_pair_never_shows_as_a_request`
- `a_user_cannot_request_themself`
- `approving_without_a_request_does_nothing`
- `the_user_who_declined_matches_by_asking_back`
- `dirty_users_are_taken_once`
- `asking_someone_who_asked_you_matches_the_pair`

### UNIT-11.16 — `crates/recommender/src/store/model.rs` (8)

- `a_fold_in_is_written_only_against_the_current_model`
- `a_new_save_replaces_the_old_model`
- `a_refit_is_due_only_after_a_change_and_the_waiting_time`
- `save_and_load_time` — **not run** (marked `#[ignore]`)
- `save_and_load_time_large_catalog` — **not run** (marked `#[ignore]`)
- `nothing_is_loaded_before_the_first_save`
- `a_saved_model_loads_back_the_same`
- `a_user_vector_can_be_removed`

### UNIT-11.17 — `crates/recommender/tests/demo_twins.rs` (6)

- `ada_and_deniz_share_their_favorites_and_discover_each_others`
- `action_fans_are_each_others_first_twin`
- `every_demo_user_gets_a_twin_and_no_score_under_ten_percent`
- `films_rated_by_a_single_user_do_not_make_everyone_look_like_them`
- `art_house_fans_are_each_others_first_twin`
- `the_art_house_hater_is_no_twin_of_the_art_house_fans`

### UNIT-11.18 — `crates/recommender/tests/matches.rs` (22)

- `a_match_exists_only_after_the_other_user_approves`
- `a_declined_request_gives_no_match_and_cannot_be_sent_again`
- `a_declined_request_can_be_sent_again_after_thirty_days`
- `a_withdrawn_request_disappears_and_can_be_sent_again`
- `answering_a_request_that_does_not_exist_is_not_found`
- `approving_twice_at_once_matches_and_announces_once`
- `approving_while_asking_back_matches_once`
- `approve_and_decline_at_once_have_one_winner`
- `asking_back_after_a_withdrawn_decline_is_a_new_request`
- `asking_back_after_the_decline_expired_is_a_new_request`
- `asking_someone_who_already_asked_you_matches_at_once`
- `deadlock_regression_simultaneous_requests_match_the_pair`
- `declining_publishes_match_request_declined`
- `declining_nothing_publishes_nothing`
- `each_user_on_a_list_shows_where_the_viewer_stands`
- `identity_sees_matches_through_relationship_lookup`
- `only_withdrawing_a_pending_request_publishes_match_request_withdrawn`
- `requests_that_make_no_sense_are_refused`
- `sending_a_request_twice_at_once_stores_one_request`
- `the_match_lookup_answers_for_identity`
- `withdrawing_a_declined_request_looks_like_withdrawing_a_pending_one`
- `the_user_who_declined_matches_by_asking_back`

### UNIT-11.19 — `crates/recommender/tests/recommendations.rs` (31)

- `a_failed_popular_list_is_an_error`
- `a_failed_ratings_read_falls_back_without_an_error`
- `a_film_rated_by_two_users_is_never_recommended`
- `a_film_that_bores_one_participant_comes_after_the_others`
- `a_group_nobody_can_be_scored_for_gets_popular_films`
- `a_new_user_gets_popular_films`
- `a_participant_alone_never_sees_their_own_watched_films`
- `a_matches_only_diary_counts_only_when_every_participant_is_a_match`
- `a_private_diary_does_not_leave_its_films_out_of_a_group`
- `a_visible_diary_leaves_its_films_out_of_a_group`
- `also_liked_comes_from_the_users_who_liked_the_film`
- `also_liked_counts_only_likers_with_a_public_diary`
- `also_liked_is_empty_without_a_model`
- `also_liked_lists_survive_a_restart`
- `because_you_liked_needs_a_model_and_a_liked_film`
- `because_you_liked_takes_a_film_the_user_rated_highly`
- `films_in_the_diary_are_not_recommended`
- `for_you_keeps_the_films_of_the_other_shelf_when_it_has_no_others`
- `for_you_lists_unwatched_films_in_predicted_order`
- `for_you_tells_the_predicted_ratings_and_the_rating_count`
- `group_scores_agree_with_the_suggestion_order`
- `group_suggestions_leave_out_the_films_already_on_the_night`
- `group_suggestions_rank_by_the_group_and_leave_out_watched_films`
- `home_shows_no_film_on_both_shelves_and_for_you_stays_full`
- `participants_with_few_ratings_do_not_count_but_their_films_are_left_out`
- `without_a_model_a_group_gets_popular_films_and_no_scores`
- `the_popular_fallback_keeps_a_private_diary_too`
- `too_few_ratings_get_popular_films_they_have_not_watched`
- `too_few_ratings_tell_how_many_more_are_needed`
- `without_a_model_nothing_is_predicted_or_asked_for`
- `without_a_model_popular_films_are_returned`

### UNIT-11.20 — `crates/recommender/tests/twin_scenarios.rs` (15)

- `a_fold_in_moves_a_user_to_the_twins_of_their_new_taste_before_any_refit`
- `a_user_with_the_opposite_ratings_is_no_twin`
- `a_mixed_movie_night_gets_the_films_nobody_minds_first`
- `a_twin_list_is_ordered_by_score_within_the_shown_range`
- `a_user_with_too_few_ratings_left_has_no_twins_and_is_on_no_list`
- `every_user_of_the_scenario_has_rated_over_a_hundred_films`
- `a_user_with_the_same_ratings_is_the_first_twin_at_full_match`
- `the_group_with_the_opposite_taste_is_on_no_list`
- `a_users_first_twins_are_the_members_of_their_own_taste_group`
- `for_you_suggests_unwatched_films_the_users_group_loves`
- `after_a_refit_a_user_whose_taste_changed_gets_twins_of_the_new_taste`
- `the_model_predicts_held_out_ratings_better_than_the_users_mean`
- `the_percent_of_a_pair_is_the_same_from_both_sides_and_on_the_list`
- `the_more_two_users_agree_the_higher_their_percent`
- `two_refits_on_the_same_ratings_give_the_same_twins`

### UNIT-11.21 — `crates/recommender/tests/user_keys.rs` (1)

- `deleting_an_account_removes_its_recommender_rows`

## CMP-12 — Notification

### UNIT-12.1 — `crates/notification/src/domain.rs` (16)

- `a_long_reason_is_cut`
- `a_long_subject_is_cut`
- `a_missing_actor_reads_as_someone`
- `a_missing_subject_falls_back_to_the_generic_text`
- `a_new_owner_is_told_so`
- `a_night_without_a_title_is_named_by_its_room`
- `every_kind_names_its_subject_and_marks_the_key_part`
- `every_kind_has_parts_that_join_to_its_text`
- `every_kind_reads_back_from_its_name`
- `message_texts_count_the_combined_messages`
- `pages_are_1_to_1000`
- `removed_content_is_named_by_its_kind`
- `verification_notices_are_not_screening_notices`
- `screening_notices_link_to_a_night_or_an_event`
- `removal_texts_name_the_content_and_the_reason`
- `verification_texts_follow_the_copy_and_add_the_reason`

### UNIT-12.2 — `crates/notification/src/release.rs` (1)

- `a_film_id_goes_through_the_target_column_unchanged`

### UNIT-12.3 — `crates/notification/tests/blocks.rs` (5)

- `a_suspended_users_notifications_are_hidden_while_the_suspension_lasts`
- `a_blocked_user_causes_no_notification`
- `reading_a_conversation_leaves_a_hidden_message_notice_unread`
- `a_block_hides_the_notifications_its_users_caused_before`
- `removing_a_room_deletes_notices_with_its_name`

### UNIT-12.4 — `crates/notification/tests/notifications.rs` (70)

- `a_failed_lookup_still_notifies`
- `a_deleted_reporter_does_not_stop_the_others`
- `a_closed_room_takes_its_notifications_off_every_members_lists`
- `a_closed_room_hides_its_notifications_for_everyone`
- `a_film_missing_from_the_catalogue_is_an_error`
- `a_failed_photo_lookup_still_delivers_the_notice`
- `a_message_after_the_notification_was_read_starts_a_new_one`
- `a_notice_carries_the_actors_photo_for_its_reader`
- `a_match_request_notifies_only_its_target`
- `a_private_message_notifies_its_recipient_with_a_link_to_the_conversation`
- `a_read_spoiler_mark_notice_stays_after_the_mark_is_removed`
- `a_read_match_request_notice_stays_after_the_withdrawal`
- `a_removal_hides_the_rooms_notifications_but_keeps_the_removal_notice`
- `a_rejection_and_a_revocation_carry_the_reason_the_applicant_sees`
- `a_removal_takes_the_rooms_notices_off_before_the_removal_notice_arrives`
- `a_removal_leaves_the_reporters_notice_alone`
- `a_removed_spoiler_mark_takes_its_unread_notice_with_it`
- `a_spoiler_mark_tells_the_author_once_without_naming_the_marker`
- `a_second_removal_while_the_first_notice_is_unread_tells_the_new_reason`
- `a_reviewed_report_tells_each_reporter_and_nobody_else`
- `a_screening_notice_reaches_each_recipient_once`
- `a_verification_decision_notifies_only_the_applicant`
- `a_suspended_user_causes_no_notification`
- `a_verified_actor_carries_the_account_type`
- `a_withdrawn_match_request_leaves_the_targets_open_lists`
- `an_approved_match_notifies_the_user_who_asked_first`
- `a_withdrawn_match_request_takes_back_its_unread_notice`
- `an_old_release_reminder_still_names_its_film`
- `an_offline_recipient_finds_the_notification_later`
- `an_unknown_recipient_or_actor_is_skipped`
- `an_online_recipient_gets_the_notification_and_the_counter_live`
- `an_unknown_screening_notice_is_ignored`
- `event_reminder_names_film_and_venue`
- `exactly_one_full_page_has_no_more`
- `declining_marks_the_request_notice_read`
- `approving_marks_the_request_notice_read`
- `handling_the_decline_twice_is_harmless`
- `leaving_a_room_hides_its_notifications_for_that_user_only`
- `leaving_a_room_takes_its_notifications_off_the_users_open_lists`
- `mark_all_as_read_sets_the_counter_to_zero_for_that_user_only`
- `night_decided_names_the_winner`
- `night_live_carries_the_winners_poster`
- `nothing_is_sent_when_nothing_was_deleted`
- `messages_from_one_sender_are_combined_while_unread`
- `notifications_older_than_90_days_are_deleted`
- `opening_a_notification_marks_it_read_and_lowers_the_counter`
- `nothing_to_mark_is_fine`
- `other_events_create_nothing`
- `pages_are_1_to_1000`
- `reading_tells_the_users_other_connections`
- `reading_a_conversation_marks_its_message_notice_read`
- `reading_marks_only_that_conversations_notice`
- `removed_content_notifies_its_author_with_the_reason`
- `removed_content_hides_the_notifications_that_link_to_it`
- `removed_content_takes_its_notifications_off_the_open_lists`
- `review_removal_names_the_film`
- `room_moderator_and_removal_notices_link_to_the_room`
- `room_notices_name_the_room`
- `the_list_comes_newest_first_in_pages_of_20`
- `someone_elses_or_an_unknown_notification_is_not_found`
- `the_new_owner_hears_that_they_own_the_room`
- `the_requester_gets_nothing_on_a_decline`
- `the_same_removal_delivered_twice_changes_nothing`
- `the_same_review_twice_gives_one_notice_per_reporter`
- `the_same_event_twice_creates_one_notification`
- `the_same_message_twice_counts_once`
- `the_same_verification_decision_twice_gives_one_notice`
- `two_reviewed_items_are_two_notices`
- `the_subject_is_read_once_per_event`
- `the_unread_list_pages_only_unread_notifications`

### UNIT-12.5 — `crates/notification/tests/release_reminders.rs` (9)

- `a_film_missing_from_the_catalogue_or_without_watchers_reminds_nobody`
- `a_reminder_carries_the_poster`
- `a_user_without_the_film_on_their_watchlist_gets_nothing`
- `a_deleted_watcher_does_not_stop_the_others`
- `the_reminder_arrives_live_with_the_film_id`
- `other_notices_have_no_film`
- `every_watcher_gets_one_reminder_that_opens_the_film`
- `the_same_event_twice_leaves_one_reminder_even_after_it_was_read`
- `two_films_released_on_the_same_day_are_two_reminders`

## CMP-13 — Chat

### UNIT-13.1 — `crates/chat/src/domain.rs` (24)

- `a_card_is_keyed_by_its_kind_and_id`
- `a_pair_has_one_order_whoever_comes_first`
- `a_long_message_is_cut_to_140_characters`
- `a_public_room_passes_only_to_a_verified_member`
- `a_public_room_without_a_verified_member_becomes_private`
- `a_spoiler_has_no_preview`
- `a_suspended_member_never_inherits`
- `an_empty_description_is_none_and_a_long_one_is_refused`
- `invite_codes_use_only_the_alphabet_and_every_character_of_it`
- `invite_codes_are_entered_case_insensitively_and_checked`
- `messages_have_1_to_2000_characters_and_lose_trailing_space`
- `marks_spread_over_31_days_do_not`
- `one_room_counts_once_a_day_whoever_marks`
- `only_the_owner_and_room_moderators_may_moderate`
- `previews_cut_at_140_characters_and_flatten_lines`
- `room_names_have_3_to_50_characters_after_trimming`
- `the_day_is_the_istanbul_day`
- `three_counted_marks_within_30_days_reach_the_threshold`
- `the_longest_standing_room_moderator_becomes_the_owner`
- `kinds_and_roles_round_trip_through_their_stored_names`
- `two_rooms_count_twice_on_one_day`
- `like_patterns_take_wildcards_literally`
- `timeline_items_serialize_with_a_kind`
- `without_room_moderators_the_longest_standing_member_becomes_the_owner`

### UNIT-13.2 — `crates/chat/tests/account_deletion.rs` (13)

- `a_deleted_owners_room_announces_its_new_owner`
- `a_card_outlives_the_account_of_its_creator`
- `a_conversation_ends_when_one_side_deletes_their_account`
- `a_failed_deletion_hands_nothing_over_and_announces_nothing`
- `a_room_moderator_takes_over_from_a_deleted_owner`
- `a_failing_chat_step_says_why_without_personal_data`
- `a_room_left_while_the_deletion_waits_is_skipped`
- `a_room_closed_while_the_deletion_waits_is_skipped`
- `a_room_whose_owner_deleted_their_account_can_still_be_reported`
- `deleting_the_last_member_closes_the_room`
- `the_owner_deleting_their_account_hands_the_room_over`
- `the_users_own_chat_data_goes_with_the_account`
- `what_a_room_moderator_did_stays_after_their_account_goes`

### UNIT-13.3 — `crates/chat/tests/blocks.rs` (16)

- `a_block_asks_both_sides_open_shared_rooms_to_read_again`
- `a_blocked_conversation_is_not_found_when_read_directly`
- `a_blocked_conversation_is_not_found_on_any_call`
- `a_conversation_cannot_be_opened_across_a_block`
- `a_suspended_members_messages_stay_hidden_from_the_room_staff`
- `a_conversation_is_hidden_from_both_users_while_a_block_exists`
- `a_message_from_a_blocked_user_is_not_delivered_live`
- `a_member_who_blocks_the_room_staff_still_reaches_them_unmarked`
- `a_suspended_users_messages_are_hidden`
- `the_owner_sees_a_blocked_members_messages_collapsed`
- `other_events_and_a_block_without_shared_rooms_send_nothing`
- `messages_of_a_blocked_user_are_missing_from_the_history`
- `the_room_list_previews_no_message_of_a_member_the_owner_blocked`
- `the_room_staff_get_a_blocked_members_message_live`
- `the_room_list_previews_a_member_who_blocked_the_owner`
- `the_room_staff_can_reply_to_a_blocked_members_message`

### UNIT-13.4 — `crates/chat/tests/caps.rs` (5)

- `a_room_has_at_most_10_active_invite_codes`
- `conversations_do_not_use_up_the_100_rooms`
- `removed_users_come_in_pages_of_50_newest_first`
- `a_user_is_in_at_most_100_rooms`
- `rooms_that_closed_do_not_count`

### UNIT-13.5 — `crates/chat/tests/connections.rs` (4)

- `a_room_left_after_subscribing_stops_at_once`
- `a_new_connection_gets_the_open_rooms_and_conversations_of_its_user`
- `a_leave_dropped_during_its_commit_still_stops_the_room`
- `a_removal_dropped_during_its_commit_still_stops_the_room`

### UNIT-13.6 — `crates/chat/tests/conversations.rs` (12)

- `a_conversation_with_yourself_is_refused`
- `a_suspended_match_cannot_be_messaged`
- `a_conversation_hidden_by_a_block_frees_its_place`
- `a_user_in_100_rooms_still_gets_a_new_conversation`
- `an_existing_conversation_opens_at_the_limit`
- `matched_users_open_one_conversation_that_both_are_in`
- `a_conversation_names_the_other_person`
- `only_matched_users_can_open_one`
- `opening_again_from_either_side_gives_the_same_conversation`
- `nobody_with_200_conversations_gets_a_new_one`
- `the_conversation_testing_helper_makes_is_found_too`
- `the_other_user_receives_the_first_message_live`

### UNIT-13.7 — `crates/chat/tests/counts.rs` (1)

- `counts_its_own_records`

### UNIT-13.8 — `crates/chat/tests/invites.rs` (15)

- `a_room_moderator_creates_a_code_valid_for_7_days`
- `a_removed_user_is_told_only_that_the_code_is_invalid`
- `a_code_of_a_closed_room_is_invalid`
- `a_full_room_refuses_a_valid_code`
- `active_codes_are_not_earlier_codes`
- `at_most_20_earlier_codes_are_listed`
- `a_valid_code_lets_a_user_join_and_is_entered_in_any_case`
- `codes_ended_over_30_days_ago_are_left_out`
- `non_members_get_not_found`
- `joining_with_a_code_starts_the_room_frames`
- `members_cannot_read_earlier_codes`
- `only_the_owner_and_room_moderators_of_a_private_room_manage_codes`
- `revoking_twice_or_an_unknown_code_is_harmless`
- `revoked_and_expired_codes_are_listed_newest_first`
- `wrong_expired_and_revoked_codes_are_all_invalid`

### UNIT-13.9 — `crates/chat/tests/limits.rs` (14)

- `a_user_creates_at_most_10_rooms_a_day`
- `a_user_creates_at_most_20_invite_codes_a_day`
- `a_user_joins_public_rooms_at_most_30_times_an_hour`
- `a_user_changes_spoiler_marks_at_most_30_times_an_hour`
- `an_owner_edits_rooms_at_most_20_times_an_hour`
- `a_user_sends_at_most_30_messages_a_minute`
- `an_owner_changes_room_roles_at_most_30_times_an_hour`
- `idle_limit_keys_are_forgotten`
- `one_address_tries_at_most_30_wrong_invite_codes_an_hour`
- `one_ipv6_64_shares_the_30_wrong_invite_codes`
- `parallel_wrong_invite_codes_never_exceed_the_failure_limit`
- `ten_wrong_invite_codes_an_hour_stop_a_user_from_trying_more`
- `valid_invite_codes_do_not_count_as_wrong_ones`
- `valid_invite_codes_do_not_use_up_the_address`

### UNIT-13.10 — `crates/chat/tests/members.rs` (15)

- `a_plain_member_cannot_remove_anyone_and_a_stranger_finds_no_room`
- `a_removed_member_stops_receiving_the_room_and_is_told`
- `a_room_moderator_removes_a_member_who_cannot_come_back_until_it_is_lifted`
- `joining_a_public_room_tells_its_open_room_and_nobody_outside`
- `appointing_or_dismissing_a_room_moderator_tells_the_open_room`
- `editing_a_room_tells_the_open_room_unless_it_is_refused_or_changes_nothing`
- `members_come_with_their_join_dates_longest_standing_first`
- `members_see_the_member_list_with_roles`
- `joining_with_an_invite_code_tells_the_open_room`
- `only_the_owner_gives_room_roles_and_never_the_owner_role`
- `only_the_owner_and_room_moderators_see_and_lift_removals`
- `the_owner_cannot_be_removed_and_moderators_cannot_remove_each_other`
- `the_owner_appoints_and_dismisses_room_moderators`
- `removals_show_when_and_by_whom`
- `a_removal_keeps_the_removers_name_after_their_account_is_deleted`

### UNIT-13.11 — `crates/chat/tests/messages.rs` (18)

- `a_broadcast_cannot_pretend_to_be_a_chat_frame`
- `a_broadcast_reaches_the_members_of_the_room`
- `a_blocked_text_is_refused_and_nothing_is_stored_or_announced`
- `a_message_is_stored_then_announced_and_delivered`
- `a_message_of_another_room_or_a_card_cannot_be_deleted_here`
- `a_new_card_is_delivered_once`
- `a_non_member_cannot_send`
- `a_private_message_also_names_its_recipient_for_the_notification`
- `a_sent_message_is_stored_without_trailing_space`
- `a_spoiler_about_an_unknown_film_is_refused`
- `a_spoiler_keeps_its_tag_and_film`
- `cards_and_messages_share_one_timeline`
- `the_author_deletes_a_message_and_the_others_see_message_deleted`
- `room_moderators_delete_any_message_and_members_only_their_own`
- `empty_and_too_long_messages_are_refused`
- `the_history_comes_in_pages_of_50_newest_first`
- `the_history_is_only_for_members`
- `the_live_message_names_its_author_like_the_history`

### UNIT-13.12 — `crates/chat/tests/mute.rs` (6)

- `a_non_member_cannot_mute`
- `a_muted_conversation_sends_no_direct_message_event`
- `leaving_ends_the_mute`
- `a_member_mutes_and_unmutes_a_room`
- `the_other_side_of_a_muted_conversation_still_hears`
- `muting_is_per_member`

### UNIT-13.13 — `crates/chat/tests/people.rs` (1)

- `live_frames_ask_for_the_anonymous_view`

### UNIT-13.14 — `crates/chat/tests/pool.rs` (2)

- `a_public_room_passes_on_without_a_second_connection`
- `a_deleted_owners_public_room_passes_on_without_a_second_connection`

### UNIT-13.15 — `crates/chat/tests/replies.rs` (7)

- `a_live_quote_of_a_suspended_author_is_unavailable`
- `a_reply_quotes_its_message`
- `a_member_blocked_with_the_quoted_author_does_not_get_the_reply_live`
- `a_reply_to_another_rooms_message_is_refused`
- `a_reply_to_a_card_a_deleted_or_a_removed_message_is_refused`
- `a_reply_to_a_hidden_authors_message_is_refused_like_an_unknown_one`
- `a_reply_survives_the_quoted_authors_account_deletion`

### UNIT-13.16 — `crates/chat/tests/room_contract.rs` (28)

- `a_conversation_does_not_exist_for_a_third_user`
- `a_closed_room_does_not_exist_even_for_its_members`
- `a_card_can_be_posted_in_a_conversation`
- `a_card_belongs_to_one_room`
- `a_member_of_a_public_room_has_the_member_role`
- `a_member_posts_a_card_and_a_retry_adds_nothing`
- `a_conversation_has_no_room_name`
- `a_member_who_left_is_not_listed`
- `a_non_member_cannot_post_a_card`
- `a_member_who_left_or_was_removed_loses_access_at_once`
- `a_public_room_is_not_joined_by_asking`
- `a_private_room_does_not_exist_for_a_non_member`
- `an_unknown_room_is_not_found`
- `an_unknown_room_has_no_name`
- `a_room_moderator_may_moderate`
- `both_users_of_a_conversation_are_plain_members`
- `members_are_listed_longest_standing_first`
- `members_of_an_unknown_or_closed_room_are_not_found`
- `different_cards_are_different_timeline_items`
- `room_access_answers_like_ensure_member`
- `room_access_sends_another_areas_frame_and_refuses_chat_kinds`
- `room_name_reads_a_closed_and_a_removed_room`
- `rooms_of_leaves_out_a_blocked_conversation`
- `room_name_reads_an_open_room`
- `the_owner_is_a_member_with_the_owner_role`
- `rooms_of_leaves_out_closed_rooms`
- `rooms_of_lists_open_rooms_and_conversations`
- `two_users_have_one_conversation_whoever_opens_it`

### UNIT-13.17 — `crates/chat/tests/room_list.rs` (6)

- `a_deleted_message_shows_as_deleted`
- `a_card_is_a_last_message`
- `a_blocked_users_message_is_not_the_last_message`
- `a_removed_message_is_never_the_last_message`
- `a_suspended_users_message_is_not_the_last_message_for_members`
- `the_list_shows_each_rooms_newest_message`

### UNIT-13.18 — `crates/chat/tests/rooms.rs` (40)

- `a_member_leaving_announces_no_owner`
- `a_lone_owner_has_no_successor`
- `a_conversation_and_a_closed_room_have_no_preview`
- `a_conversation_is_read_even_if_its_notice_cannot_be`
- `a_private_conversation_is_not_created_as_a_room`
- `a_member_who_leaves_loses_the_room`
- `a_private_conversation_cannot_be_left`
- `a_new_member_does_not_count_older_messages_as_unread`
- `a_private_room_cannot_be_joined_from_outside`
- `a_room_does_not_exist_for_a_non_member`
- `a_room_closes_when_its_last_member_leaves`
- `a_private_room_has_no_preview`
- `a_search_has_at_most_100_characters`
- `a_room_name_with_an_insecure_link_is_refused_and_nothing_is_stored`
- `an_owner_leaving_announces_the_new_owner`
- `anyone_can_preview_an_open_public_room`
- `joining_starts_and_leaving_stops_the_room_frames`
- `anyone_joins_a_public_room_and_joining_again_changes_nothing`
- `leaving_is_announced_and_the_last_leave_closes_the_room`
- `joins_at_the_same_time_never_pass_the_limit`
- `marking_read_needs_membership`
- `my_rooms_show_the_other_user_of_a_conversation_and_hide_closed_rooms`
- `my_rooms_count_the_other_members_unread_messages_until_opened`
- `only_the_owner_edits_the_room`
- `only_the_owner_sees_a_successor`
- `public_rooms_are_listed_most_members_first_and_private_rooms_never`
- `only_verified_users_create_public_rooms`
- `public_rooms_are_searched_by_name_ignoring_case_and_wildcards`
- `room_names_and_descriptions_are_checked`
- `the_database_refuses_names_and_messages_of_the_wrong_length`
- `the_creator_of_a_private_room_is_its_owner_and_first_member`
- `the_101st_member_is_refused_until_someone_leaves`
- `the_most_recently_active_room_comes_first`
- `the_last_member_leaving_announces_no_owner`
- `the_longest_standing_room_moderator_takes_over_from_a_leaving_owner`
- `the_others_are_told_who_left`
- `without_room_moderators_the_longest_standing_member_takes_over`
- `without_room_moderators_the_successor_is_the_longest_standing_member`
- `the_public_room_list_has_pages_of_20`
- `the_owner_sees_the_longest_standing_room_moderator_as_successor`

### UNIT-13.19 — `crates/chat/tests/sources.rs` (22)

- `a_deleted_message_cannot_be_reported`
- `a_conversation_is_not_a_reportable_room`
- `a_conversation_context_has_no_neighbours`
- `a_message_context_has_its_room_and_neighbours`
- `a_removed_room_is_closed_for_everyone`
- `a_removed_message_is_gone_for_members_and_kept_for_staff`
- `a_restored_room_gets_an_owner_or_stays_closed`
- `a_restored_message_is_back_in_the_history`
- `a_restored_room_opens_again_unless_it_was_closed_before`
- `a_room_context_is_the_room`
- `a_message_of_a_blocked_conversation_can_still_be_reported`
- `a_room_report_names_who_wrote_its_texts_not_the_new_owner`
- `anyone_sees_a_public_room_and_only_members_a_private_one`
- `around_zero_gives_only_the_room`
- `a_report_reads_the_message_as_the_reporter`
- `context_around_is_capped_at_10`
- `context_includes_deleted_and_removed_neighbours`
- `members_and_staff_see_a_message_and_strangers_do_not`
- `restoring_a_message_that_is_gone_is_not_found`
- `staff_who_are_members_see_removed_messages_marked_in_the_history`
- `the_members_and_screenings_learn_once_that_a_room_was_removed`
- `a_room_report_keeps_the_writers_name_after_their_account_is_deleted`

### UNIT-13.20 — `crates/chat/tests/spoiler_marks.rs` (18)

- `a_deleted_marked_message_is_still_shown_to_the_moderator`
- `a_fourth_counted_mark_joins_the_open_item`
- `a_mark_removed_later_leaves_the_open_item`
- `a_room_moderator_marks_a_message_and_every_reader_sees_it_hidden`
- `a_room_moderator_or_owner_cannot_remove_the_mark_on_their_own_message`
- `a_removed_mark_is_not_counted`
- `a_room_moderator_removes_the_mark`
- `an_item_closed_for_reports_alone_does_not_reset_the_count`
- `after_a_dismissed_item_the_old_marks_no_longer_count`
- `a_private_conversation_has_no_spoiler_marks`
- `marking_twice_tells_the_author_once`
- `marks_spread_over_31_days_open_nothing`
- `members_cannot_mark_and_the_author_cannot_remove_a_mark`
- `marks_within_30_days_by_one_room_moderator_open_an_item`
- `only_other_members_text_messages_can_be_marked`
- `three_room_moderators_of_one_room_count_once_a_day`
- `the_third_counted_mark_puts_the_author_in_the_queue_with_the_marks`
- `three_marks_by_one_room_moderator_on_one_day_count_once`

### UNIT-13.21 — `crates/chat/tests/succession.rs` (7)

- `a_public_room_without_a_verified_member_becomes_private`
- `a_public_room_passes_to_the_longest_standing_verified_member`
- `a_suspended_member_does_not_inherit_a_room`
- `a_room_with_only_suspended_members_left_closes`
- `a_deleted_owners_public_room_without_a_verified_member_becomes_private`
- `a_deleted_owners_public_room_passes_to_a_verified_member`
- `the_owner_is_shown_the_successor_the_same_rule_picks`

## CMP-14 — Screenings

### UNIT-14.1 — `crates/screenings/src/domain.rs` (47)

- `a_film_already_on_the_night_is_refused`
- `a_deadline_in_the_past_names_the_deadline`
- `a_film_can_be_added_until_the_list_is_full`
- `a_full_list_of_voted_films_asks_for_nothing`
- `a_live_ended_or_cancelled_night_cannot_change`
- `a_new_night_asks_for_five_suggestions`
- `a_night_ends_after_the_runtime_or_two_hours`
- `a_higher_group_score_breaks_the_tie`
- `a_film_without_a_score_makes_the_first_added_win`
- `a_night_still_waiting_for_a_pick_at_the_start_is_cancelled`
- `a_start_beyond_180_days_is_refused`
- `a_scheduled_night_goes_live_at_the_start_and_ends_after_the_film`
- `a_participant_has_voted_when_every_current_candidate_has_their_vote`
- `a_ticket_card_stays_until_thirty_six_hours_after_the_start`
- `a_title_is_counted_in_characters`
- `a_tie_lists_the_tied_candidates_oldest_first`
- `added_films_limit_the_suggestions_to_ten_candidates`
- `after_voting_only_the_start_changes`
- `an_event_is_open_until_it_starts_unless_cancelled`
- `an_event_starts_in_the_future_and_within_a_year`
- `ended_and_cancelled_nights_have_no_step`
- `equal_best_scores_go_to_the_candidate_added_first_among_them`
- `event_texts_are_trimmed_and_the_venue_is_required`
- `event_texts_have_length_limits`
- `every_state_round_trips_through_its_stored_name`
- `no_yes_vote_lets_the_creator_pick`
- `only_two_participants_or_the_creator_alone_refresh`
- `only_nights_that_are_not_live_or_over_can_be_changed`
- `passing_the_floor_beats_a_higher_mean`
- `room_list_pages_run_from_one_to_a_thousand`
- `sources_round_trip`
- `the_deadline_must_be_before_the_start`
- `the_event_reminder_is_due_a_day_before_once`
- `suggestions_skip_kept_films_and_repeats_and_stop_at_the_number_asked`
- `the_most_yes_votes_win`
- `the_pick_must_be_a_candidate_of_a_night_waiting_for_it`
- `the_voting_reminder_is_due_in_the_last_hour_once`
- `titles_are_trimmed_and_an_empty_title_is_none`
- `unvoted_suggestions_are_replaced_and_voted_ones_count_towards_five`
- `valid_night_times_are_accepted`
- `voting_closes_at_the_deadline_and_not_earlier`
- `voting_is_open_until_the_deadline_while_the_state_is_voting`
- `while_voting_both_times_can_change`
- `with_no_candidates_nobody_has_voted`
- `while_voting_the_kept_deadline_must_stay_before_the_new_start`
- `without_the_engine_the_first_added_wins`
- `a_start_in_the_past_names_the_start`

### UNIT-14.2 — `crates/screenings/src/service/people.rs` (1)

- `more_people_than_profile_reads_at_once_still_get_their_photos`

### UNIT-14.3 — `crates/screenings/tests/counts.rs` (1)

- `counts_its_own_records`

### UNIT-14.4 — `crates/screenings/tests/events.rs` (33)

- `a_cancelled_event_names_its_canceller_and_note`
- `a_blocked_creators_event_cancel_note_is_hidden_but_named`
- `a_blocked_room_moderator_event_canceller_is_hidden`
- `a_blocked_user_is_hidden_from_the_going_list_of_the_user_who_blocked_them`
- `a_film_outside_the_catalogue_is_refused`
- `a_date_in_the_past_or_beyond_a_year_is_refused`
- `a_cancelled_event_refuses_joins_changes_and_tickets_and_leaves_the_cards`
- `a_change_is_checked_like_a_new_event`
- `a_public_room_works_like_a_private_one`
- `a_missing_venue_an_http_link_and_a_bad_note_are_refused`
- `a_member_creates_an_event_with_its_card_and_is_the_first_one_going`
- `a_member_who_left_and_a_closed_room_lose_the_events`
- `a_room_moderator_cancelling_is_recorded_as_such`
- `a_room_moderators_event_note_is_refused`
- `a_suspended_user_is_left_out_of_the_going_list_but_counted`
- `an_event_cannot_be_created_in_a_private_conversation`
- `an_event_page_outside_one_to_a_thousand_is_refused`
- `changing_only_the_venue_keeps_no_previous_start`
- `joining_or_leaving_after_the_start_is_refused`
- `for_a_non_member_the_room_and_its_events_do_not_exist`
- `members_join_and_leave_until_the_start_and_repeating_changes_nothing`
- `moving_an_event_keeps_its_previous_start`
- `nothing_changes_after_the_start`
- `only_someone_going_can_mark_a_ticket_and_leaving_drops_it`
- `only_the_creator_changes_an_events_texts_and_links`
- `the_card_shows_the_films_title_year_and_poster`
- `people_going_show_their_username_and_blue_tick`
- `the_creator_and_room_moderators_change_an_event_and_others_may_not`
- `the_room_lists_its_events_latest_date_first`
- `the_room_lists_its_events_twenty_a_page`
- `ticket_cards_are_mine_ordered_by_date_and_gone_36_hours_after_the_start`
- `ticket_cards_are_the_twenty_soonest`
- `ticket_cards_skip_rooms_the_actor_can_no_longer_see`

### UNIT-14.5 — `crates/screenings/tests/group_films.rs` (3)

- `films_already_on_the_night_are_not_suggested_again`
- `without_a_model_there_are_no_scores_for_a_tie`
- `suggestions_are_the_recommenders_group_list`

### UNIT-14.6 — `crates/screenings/tests/jobs.rs` (14)

- `a_late_run_catches_up_on_every_step`
- `a_cancelled_night_is_left_alone`
- `a_clear_winner_is_decided_by_votes_with_its_yes_count`
- `a_deleted_voter_does_not_change_the_stored_yes_count`
- `a_night_still_voting_has_no_decision`
- `a_scheduled_night_goes_live_at_the_start_and_ends_after_the_film`
- `a_tie_goes_to_the_better_group_score_of_the_final_participants`
- `a_tie_is_decided_by_tie_break`
- `a_tie_with_an_unscored_film_goes_to_the_film_added_first`
- `a_tie_without_an_engine_goes_to_the_film_added_first`
- `running_the_job_twice_does_each_step_once`
- `the_winners_runtime_sets_when_the_night_ends`
- `voting_closes_at_the_deadline_with_the_most_yes_votes`
- `without_a_yes_vote_the_night_waits_for_a_pick_until_the_start`

### UNIT-14.7 — `crates/screenings/tests/limits.rs` (4)

- `a_user_creates_at_most_ten_nights_and_events_an_hour`
- `the_61st_write_in_a_minute_is_refused_for_that_user_only`
- `a_room_holds_at_most_ten_upcoming_film_events`
- `a_room_holds_at_most_five_open_movie_nights`

### UNIT-14.8 — `crates/screenings/tests/live.rs` (4)

- `the_minute_job_and_the_pick_announce_the_new_state`
- `a_member_leaving_the_room_updates_its_nights`
- `every_change_to_an_event_reaches_the_open_room`
- `every_change_to_a_night_reaches_the_open_room_with_its_id_only`

### UNIT-14.9 — `crates/screenings/tests/mine.rs` (11)

- `a_blocked_participant_is_left_out_of_the_list_but_counted`
- `an_event_in_a_room_i_left_is_not_mine`
- `a_night_in_a_room_i_left_is_not_mine`
- `a_night_in_a_blocked_conversation_is_not_mine`
- `my_events_are_the_ones_i_go_to_soonest_first`
- `ended_cancelled_and_removed_nights_are_not_mine`
- `my_nights_are_the_open_ones_i_take_part_in`
- `cancelled_removed_and_long_past_events_are_not_mine`
- `my_nights_put_live_first_then_the_next_deadline_or_start`
- `nights_i_did_not_join_are_not_mine`
- `my_nights_page_by_20`

### UNIT-14.10 — `crates/screenings/tests/nights.rs` (45)

- `a_blocked_participants_mark_is_hidden_but_counted`
- `a_blocked_note_is_refused`
- `a_blocked_creators_cancel_note_is_hidden_but_named`
- `a_blocked_room_moderator_canceller_is_hidden`
- `a_cancelled_night_names_its_canceller_and_note`
- `a_blocked_user_is_hidden_from_participants_and_added_by`
- `a_duplicate_a_full_list_and_an_unknown_film_are_refused`
- `a_deleted_cancellers_name_stays`
- `a_failing_recommender_does_not_stop_a_night_or_a_join`
- `a_film_without_details_has_empty_lists`
- `a_join_replaces_the_unvoted_suggestions_and_keeps_the_voted_ones`
- `a_long_note_is_refused`
- `a_match_left_alone_keeps_the_suggestions`
- `a_member_creates_a_night_and_is_its_first_participant`
- `a_member_who_left_and_a_closed_room_lose_the_nights`
- `a_new_night_gets_the_group_suggestions`
- `a_new_time_follows_the_same_rules`
- `a_night_page_outside_one_to_a_thousand_is_refused`
- `a_participant_adds_films_and_others_may_not`
- `a_room_moderator_cancelling_is_named`
- `a_room_moderators_note_is_refused`
- `a_suspended_participant_is_left_out_of_the_list_but_counted`
- `a_vote_repeats_and_changes_and_only_the_voter_sees_it`
- `cancelling_records_who_did_it_and_a_cancelled_night_is_closed`
- `candidates_carry_directors_and_platforms`
- `films_cannot_be_added_after_the_deadline`
- `in_a_private_conversation_both_users_take_part`
- `for_a_non_member_the_room_and_its_nights_do_not_exist`
- `joining_or_leaving_after_the_deadline_is_refused`
- `leaving_takes_the_votes_and_the_last_one_leaving_cancels_the_night`
- `live_night_view_always_has_ends_at`
- `members_join_and_leave_while_voting_is_open_and_repeating_changes_nothing`
- `moving_a_night_keeps_its_previous_start`
- `moving_only_the_deadline_keeps_the_previous_start_unchanged`
- `only_participants_vote_only_on_candidates_and_only_before_the_deadline`
- `people_on_a_night_show_their_username_and_blue_tick`
- `platforms_follow_the_viewers_country`
- `suggestions_never_pass_five_or_fill_the_list_beyond_ten`
- `suspended_participants_are_left_out_of_the_group`
- `the_creator_and_room_moderators_change_the_time_and_others_may_not`
- `the_creator_left_alone_still_gets_suggestions`
- `the_night_marks_who_finished_voting`
- `the_room_lists_its_nights_newest_first`
- `the_room_lists_its_nights_twenty_a_page`
- `times_outside_the_rules_and_bad_titles_are_refused`

### UNIT-14.11 — `crates/screenings/tests/notices.rs` (24)

- `a_changed_event_tells_the_others_going`
- `a_cancelled_event_sends_no_reminder`
- `a_cancelled_night_tells_the_other_participants`
- `a_cancelled_event_tells_the_others_going_but_not_someone_blocked_with_the_canceller`
- `a_decided_night_tells_every_participant`
- `a_changed_time_tells_the_other_participants`
- `a_deadline_moved_later_after_the_reminder_reminds_again`
- `a_day_before_an_event_everyone_going_is_reminded_once`
- `a_job_notice_does_not_cross_a_block_in_a_private_conversation`
- `a_failed_change_tells_nobody`
- `a_failing_reminder_claim_does_not_stop_the_other_steps`
- `a_member_blocked_with_the_creator_is_not_told_about_the_new_night`
- `a_new_event_and_going_tell_nobody`
- `a_new_night_tells_the_other_room_members`
- `a_night_cancelled_by_a_room_moderator_tells_every_participant`
- `a_night_going_live_tells_every_participant_once`
- `a_night_nobody_picked_for_is_cancelled_with_a_notice`
- `a_night_where_everyone_voted_sends_no_reminder`
- `a_night_without_a_yes_asks_its_creator_to_pick`
- `a_picked_film_tells_the_other_participants`
- `an_event_moved_later_after_the_reminder_reminds_again_and_one_moved_earlier_does_not`
- `joining_and_voting_tell_nobody`
- `an_hour_before_the_deadline_participants_who_have_not_voted_on_everything_are_reminded_once`
- `with_the_creator_gone_the_room_moderators_are_asked_to_pick`

### UNIT-14.12 — `crates/screenings/tests/photos.rs` (2)

- `a_failing_photo_port_leaves_the_photos_out`
- `the_people_carry_the_photo_the_port_gives_the_viewer`

### UNIT-14.13 — `crates/screenings/tests/pick.rs` (10)

- `a_pick_is_decided_by_pick_with_zero_yes`
- `a_member_without_a_room_role_cannot_pick_for_a_creator_who_left`
- `a_pick_after_the_start_is_too_late_and_the_night_is_cancelled`
- `a_room_moderator_picks_when_the_creator_deleted_their_account`
- `a_room_moderator_picks_when_the_creator_has_left_the_room`
- `only_a_candidate_can_be_picked_and_only_once`
- `the_creator_picks_a_candidate_and_the_night_is_scheduled`
- `outsiders_get_not_found`
- `there_is_nothing_to_pick_while_voting_is_open`
- `while_the_creator_is_in_the_room_nobody_else_picks`

### UNIT-14.14 — `crates/screenings/tests/pool.rs` (4)

- `the_group_suggestions_need_no_second_connection`
- `a_pick_needs_no_second_connection`
- `the_minute_job_breaks_a_tie_on_one_connection`
- `the_minute_job_stores_a_winner_on_one_connection`

### UNIT-14.15 — `crates/screenings/tests/rights.rs` (10)

- `a_room_moderator_may_pick_once_the_creator_deleted_their_account`
- `everyone_but_the_creator_may_report_an_event_even_once_it_started`
- `everyone_but_the_creator_may_report_a_night_even_once_it_is_live`
- `a_room_moderator_may_pick_once_the_creator_has_left`
- `nobody_may_manage_a_live_night`
- `only_the_creator_may_pick_while_they_are_in_the_room`
- `only_the_creator_may_edit_an_events_texts`
- `members_still_report_an_event_whose_creator_deleted_their_account`
- `the_creator_and_room_moderators_may_manage_a_night_and_members_may_not`
- `the_creator_and_room_moderators_may_manage_an_event_and_members_may_not`

### UNIT-14.16 — `crates/screenings/tests/room_events.rs` (9)

- `a_night_left_empty_by_a_deleted_account_is_cancelled`
- `a_closed_room_cancels_its_open_nights_and_upcoming_events`
- `a_member_who_leaves_the_room_leaves_its_open_nights_and_upcoming_events`
- `a_live_night_and_a_past_event_keep_their_people`
- `a_night_that_fails_does_not_keep_the_member_in_the_others`
- `after_the_deadline_only_the_participant_list_changes`
- `other_events_and_other_rooms_change_nothing`
- `a_removed_member_leaves_them_too`
- `the_last_participant_leaving_the_room_cancels_the_night`

### UNIT-14.17 — `crates/screenings/tests/schema.rs` (10)

- `a_film_on_a_night_or_an_event_cannot_be_deleted`
- `a_night_keeps_its_times_state_and_reason_consistent`
- `a_night_stays_with_its_creators_name_when_the_creator_deletes_their_account`
- `a_deleted_account_takes_its_participation_and_votes_and_leaves_its_candidate`
- `an_event_keeps_its_texts_and_cancellation_consistent`
- `a_note_needs_a_cancellers_name`
- `a_winner_needs_a_decision_and_a_yes_count`
- `leaving_a_night_removes_the_votes`
- `an_event_stays_and_its_going_list_loses_a_deleted_account`
- `only_a_participant_can_vote_and_only_on_a_candidate`

### UNIT-14.18 — `crates/screenings/tests/sources.rs` (13)

- `a_member_reports_a_night_through_moderation_and_an_outsider_cannot`
- `a_private_conversations_night_is_never_copied_into_the_queue`
- `a_private_conversations_night_shows_only_that_it_is_one`
- `a_deleted_creators_night_and_event_are_still_reported_scanned_and_removed`
- `a_removed_event_is_cancelled_and_hidden`
- `a_removed_live_night_is_hidden_and_stays_live`
- `a_removed_night_is_cancelled_and_hidden`
- `a_reported_night_and_event_show_their_room_and_time`
- `members_and_staff_read_a_night_and_outsiders_do_not`
- `a_restored_night_and_event_are_shown_again_still_cancelled`
- `an_events_texts_and_links_are_what_moderation_reads`
- `removing_a_night_or_an_event_tells_the_open_room`
- `the_snapshot_holds_the_creators_cancel_note`

### UNIT-14.19 — `crates/screenings/tests/subjects.rs` (5)

- `a_night_subject_has_its_room_title_and_winner`
- `a_cancelled_or_removed_night_still_has_a_subject`
- `a_cancelled_or_removed_event_still_has_a_subject`
- `an_event_subject_has_its_film_and_venue`
- `an_unknown_id_has_no_subject`
