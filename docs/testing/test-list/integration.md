# Integration tests

Appendix of the [Test Specification](../../TestSpec.md), Section 2.1. Each test runs the whole API on its own PostgreSQL database. IT-01 to IT-10 cross areas; the others check one area through the assembled API.

Names and results are those of CI run [51666012844](https://github.com/Ysk18/DuslerTiyatrosu/actions/runs/51666012844) of `main` at `25a66d73` (2026-12-24). A test ID is one test file; it passes when every test that runs in it passes.

### IT-01 — `services/api/tests/integration_account_deletion.rs` (1)

- `a_deleted_account_leaves_no_data_in_any_area`

### IT-02 — `services/api/tests/integration_admin.rs` (2)

- `a_suspension_over_http_hides_the_user_everywhere_until_lifted`
- `a_role_change_over_http_moves_the_staff_tools_and_nothing_else`

### IT-03 — `services/api/tests/integration_block_privacy.rs` (3)

- `a_suspended_users_cinema_review_and_rating_disappear`
- `a_private_section_is_not_found_for_others_while_the_cinema_stays_open`
- `a_block_hides_each_cinema_and_review_from_the_other_until_unblocked`

### IT-04 — `services/api/tests/integration_catalog_references.rs` (2)

- `a_film_outside_the_catalogue_is_not_found_everywhere_and_nothing_is_stored`
- `a_coming_soon_film_is_watchlisted_and_its_release_reminds_the_watcher`

### IT-05 — `services/api/tests/integration_google_account_deletion.rs` (1)

- `a_deleted_google_only_account_leaves_no_data_in_any_area`

### IT-06 — `services/api/tests/integration_identity_rules.rs` (8)

- `a_private_profile_hides_every_section_and_the_film_page_review`
- `a_block_follows_the_account_when_the_username_changes`
- `a_suspended_user_writes_nothing_and_comes_back_when_the_suspension_ends`
- `a_refused_deletion_keeps_every_areas_data`
- `an_unverified_account_has_no_cinema_and_cannot_be_blocked_or_reported`
- `a_verified_account_is_refused_a_rename_with_its_own_code`
- `the_diary_and_reviews_sections_hide_each_others_parts`
- `staff_browse_and_report_like_anyone`

### IT-07 — `services/api/tests/integration_moderation_reports.rs` (5)

- `texts_the_filter_refuses_are_422_and_store_nothing`
- `reviews_lists_and_profiles_reported_over_http_reach_the_queue_with_their_text`
- `content_the_reporter_cannot_see_is_not_found_and_reaches_no_queue`
- `texts_the_filter_flags_are_stored_shown_and_queued_without_a_report`
- `the_reporters_hear_that_their_report_was_reviewed`

### IT-08 — `services/api/tests/integration_ratings_recommender.rs` (2)

- `ratings_and_diary_logs_over_http_publish_rating_logged`
- `the_recommender_learns_from_ratings_logged_over_http`

### IT-09 — `services/api/tests/integration_spoiler_marks.rs` (3)

- `the_spoiler_mark_route_and_frame_are_in_the_contract`
- `a_marked_message_is_hidden_for_every_reader_and_its_author_is_told`
- `the_third_counted_mark_reaches_the_staff_queue_with_the_marks`

### IT-10 — `services/api/tests/integration_twins_recommender.rs` (3)

- `after_a_long_history_the_twin_list_shows_the_same_taste_in_score_order`
- `a_block_hides_a_twin_both_ways_and_an_unblock_brings_them_back`
- `a_newcomers_ratings_over_http_change_their_twins_before_any_refit`

### IT-11 — `services/api/tests/account_deletion.rs` (2)

- `deleting_an_account_keeps_only_the_links_of_nights_and_events`
- `deleting_an_owner_over_http_hands_the_room_over`

### IT-12 — `services/api/tests/adapters.rs` (9)

- `moderation_reads_and_removes_lists_through_profile`
- `moderation_reads_and_removes_reviews_through_profile`
- `moderation_reads_and_clears_profiles_through_profile`
- `profile_chat_photos_forwards_photo_versions`
- `notice_subjects_adapter_reads_reviews_and_lists`
- `notice_subjects_adapter_reads_each_area`
- `profile_texts_go_through_the_moderation_screen`
- `encounters_come_from_chat_and_matches`
- `the_recommender_reads_ratings_and_watched_films_from_profile`

### IT-13 — `services/api/tests/admin_http.rs` (7)

- `every_admin_route_refuses_guests_users_and_moderators`
- `history_over_http`
- `a_new_role_applies_from_the_next_request`
- `a_role_change_needs_the_admins_password_over_http`
- `list_and_detail_over_http`
- `suspend_and_lift_over_http`
- `role_changes_over_http`

### IT-14 — `services/api/tests/admin_stats_http.rs` (1)

- `every_count_equals_the_seeded_records`

### IT-15 — `services/api/tests/api_pool.rs` (1)

- `a_query_does_not_outlive_its_request`

### IT-16 — `services/api/tests/auth_http.rs` (32)

- `cookie_refresh_from_a_foreign_origin_is_unauthorized`
- `a_web_session_gets_the_answer_of_a_missing_route`
- `a_refresh_cookie_without_the_host_prefix_is_ignored`
- `a_refresh_cookie_alone_does_not_reach_a_staff_route`
- `cookie_refresh_with_no_body_answers_token_response`
- `cookie_refresh_without_origin_is_unauthorized`
- `errors_have_the_contract_codes`
- `forgot_answers_422_only_for_a_malformed_email`
- `delete_account_clears_the_cookie`
- `forgot_over_the_ip_limit_answers_429_with_retry_after`
- `forgot_over_the_limit_still_answers_202`
- `logout_without_a_token_is_no_content`
- `forgot_and_reset_over_http`
- `malformed_bodies_answer_with_the_error_contract`
- `logout_all_needs_a_bearer_token`
- `logout_clears_the_cookie_and_ends_the_session`
- `password_strength_body_is_not_logged`
- `password_strength_is_anonymous_and_json`
- `mobile_login_returns_the_refresh_token_in_the_body`
- `redeem_by_the_same_user_keeps_the_browsers_session`
- `redeem_from_a_foreign_origin_is_unauthorized`
- `refresh_without_any_token_is_unauthorized`
- `redeem_sets_the_web_cookie`
- `register_and_verify_over_http`
- `redeem_refuses_another_users_code_and_keeps_the_callers_session`
- `reset_attempts_answer_429_with_retry_after`
- `reset_check_204_and_422_json`
- `the_host_cookie_is_used_next_to_a_planted_one`
- `verify_needs_the_password_over_http`
- `web_login_sets_a_strict_http_only_host_cookie`
- `ws_ticket_route_issues_a_30_second_ticket`
- `rate_limits_answer_429_with_retry_after_and_ignore_spoofed_ips`

### IT-17 — `services/api/tests/blocks_http.rs` (4)

- `blocking_the_blocker_looks_like_blocking_anyone`
- `blocking_yourself_is_422_and_an_unknown_user_404`
- `a_user_id_that_is_not_a_uuid_is_404_and_documented`
- `block_routes_block_list_and_unblock`

### IT-18 — `services/api/tests/catalog_events.rs` (1)

- `release_reminders_are_published_on_the_shared_bus`

### IT-19 — `services/api/tests/catalog_http.rs` (5)

- `the_upcoming_list_answers_without_a_token`
- `the_film_page_names_an_upcoming_release`
- `bad_ids_are_not_found_and_bad_parameters_are_validation_errors`
- `the_routes_answer_without_a_token`
- `upcoming_is_false_on_release_day_and_after`

### IT-20 — `services/api/tests/catalog_import_pool.rs` (2)

- `the_import_and_the_api_fit_in_the_session_pooler_with_one_to_spare`
- `a_detail_save_waits_longer_than_sqlx_default_for_a_connection`

### IT-21 — `services/api/tests/catalog_screen.rs` (1)

- `the_moderators_word_list_keeps_a_film_off_coming_soon`

### IT-22 — `services/api/tests/chat_http.rs` (27)

- `a_conversation_needs_a_match_and_another_user`
- `a_deleted_quote_reads_deleted`
- `a_block_makes_the_blocked_sides_open_room_read_again`
- `a_blocked_readers_history_shows_the_quote_unavailable`
- `a_failing_photo_port_leaves_the_photos_out`
- `a_private_room_preview_is_not_found`
- `a_private_room_does_not_exist_for_a_non_member`
- `a_quoted_spoiler_has_no_preview`
- `a_room_preview_shows_what_discover_shows`
- `a_reply_is_sent_and_read_back_with_its_quote`
- `every_chat_frame_is_in_the_contract`
- `every_chat_route_is_in_the_contract`
- `a_removed_quote_reads_unavailable`
- `malformed_ids_and_queries_answer_in_the_error_contract`
- `a_verified_user_opens_a_public_room_that_others_find_and_join`
- `an_unverified_user_cannot_open_a_public_room`
- `matched_users_open_their_conversation_from_either_side`
- `member_rows_show_a_public_photo_and_hide_a_blocked_users_photo`
- `members_send_read_and_delete_messages`
- `mute_and_unmute_a_room`
- `names_carry_the_photo_version_the_port_gives`
- `opening_a_conversation_clears_its_message_notice`
- `ten_wrong_codes_answer_429_with_retry_after`
- `owners_manage_members_roles_removals_and_codes`
- `reading_someone_elses_conversation_leaves_its_notice_unread`
- `the_room_list_shows_the_last_message_but_no_spoiler_text`
- `the_removed_users_list_names_the_remover`

### IT-23 — `services/api/tests/config.rs` (16)

- `an_invalid_database_url_stops_the_start_without_showing_the_password`
- `complete_environment_is_accepted`
- `a_partial_photo_bucket_names_the_missing_variables`
- `a_remote_database_must_prove_who_it_is`
- `debug_output_hides_the_secret`
- `missing_jwt_secret_is_an_error`
- `debug_output_hides_the_photo_bucket_keys`
- `mail_settings_are_required`
- `only_a_database_on_this_machine_is_local`
- `invalid_request_limits_refuse_to_start`
- `only_a_local_site_may_keep_photos_in_memory`
- `photo_bucket_is_optional_and_read_whole`
- `request_limits_default_and_read_from_the_environment`
- `short_jwt_secret_is_an_error`
- `the_photo_endpoint_must_be_an_http_url`
- `trusted_proxies_parse_cidrs`

### IT-24 — `services/api/tests/database_roles.rs` (4)

- `migrate_refuses_to_run_as_the_role_of_the_api`
- `the_api_starts_only_on_the_schema_it_was_built_for`
- `on_a_new_server_the_api_only_reads_and_writes_rows`
- `a_server_with_one_role_is_split_while_the_old_version_can_still_restart`

### IT-25 — `services/api/tests/demo_seed.rs` (13)

- `every_demo_account_has_ratings`
- `every_rated_film_is_in_the_diary_and_the_watchlist_is_unwatched`
- `demo_accounts_find_their_first_twin_in_their_own_group`
- `the_demo_has_a_verified_account_and_a_pending_application`
- `the_demo_has_a_room_with_a_spoiler_mark_for_the_chat_acceptance_tests`
- `the_demo_has_a_room_with_a_decided_movie_night`
- `the_demo_has_the_chat_rooms_of_the_acceptance_tests`
- `the_demo_has_the_notifications_of_the_acceptance_tests`
- `the_demo_has_an_account_suspended_until_lifted`
- `the_demo_has_unread_messages_and_a_club_for_the_app_room_scenarios`
- `the_demo_has_the_spoiler_and_the_matches_of_the_chat_acceptance_tests`
- `the_named_accounts_keep_their_first_twins`
- `the_chat_acceptance_accounts_log_in_and_have_no_ratings`

### IT-26 — `services/api/tests/event_logs.rs` (1)

- `a_failed_event_handler_logs_no_user_or_film`

### IT-27 — `services/api/tests/google_http.rs` (11)

- `an_app_session_from_google_can_issue_a_web_handoff_code`
- `a_suspended_account_is_403`
- `a_web_session_from_google_cannot_issue_a_web_handoff_code`
- `a_google_only_account_cannot_unlink_and_deletes_with_a_google_token`
- `an_invalid_token_is_401_and_a_missing_one_422`
- `created_is_in_the_answer_and_the_web_gets_the_cookie`
- `me_shows_the_linked_google_account`
- `mobile_gets_the_refresh_token_in_the_body`
- `not_configured_is_404`
- `link_and_unlink_over_http`
- `linking_without_google_configured_is_404`

### IT-28 — `services/api/tests/health.rs` (2)

- `health_reports_ok_when_database_is_reachable`
- `health_reports_unavailable_when_database_is_down`

### IT-29 — `services/api/tests/match_privacy.rs` (1)

- `a_match_sees_a_matches_only_section`

### IT-30 — `services/api/tests/matches_http.rs` (31)

- `a_declined_request_still_shows_as_sent`
- `a_private_profile_shows_no_display_name_on_cards`
- `a_matches_only_profile_shows_its_name_to_a_match`
- `a_private_diary_hides_the_detail_films`
- `a_request_to_an_unknown_user_is_not_found_and_not_stored`
- `a_sent_request_leaves_sent_while_the_other_person_asks_back`
- `a_sent_request_leaves_sent_once_the_pair_matches`
- `a_request_approved_makes_a_match_both_see`
- `a_withdrawn_request_is_gone`
- `a_user_with_few_ratings_is_told_how_many_more_to_rate`
- `a_suspended_twin_is_not_listed_and_their_detail_is_not_found`
- `an_approved_tick_shows_on_the_twin_and_a_revocation_removes_it`
- `an_opted_out_user_has_no_percent_on_requests`
- `an_opt_out_keeps_existing_requests_and_matches`
- `an_opted_out_user_is_in_nobody_elses_list`
- `answering_a_request_that_does_not_exist_is_not_found`
- `cards_carry_the_display_name_and_account_type`
- `cards_have_the_photo_version_of_a_visible_profile`
- `new_match_requests_are_limited_per_day`
- `blocked_users_are_hidden_from_each_other`
- `requests_and_matches_carry_the_pair_percent`
- `the_detail_is_only_for_users_on_the_list`
- `the_relation_route_answers_for_users_who_are_not_twins`
- `the_relation_route_follows_a_request_to_a_match`
- `the_relation_route_hides_blocked_and_unknown_users`
- `the_relation_route_keeps_a_match_after_an_opt_out`
- `the_twin_list_shows_names_ticks_and_whole_percents`
- `twin_detail_counts_films_rated_by_both`
- `twin_detail_hides_the_counts_when_the_diary_is_hidden`
- `withdrawing_a_declined_request_looks_like_withdrawing_a_pending_one`
- `twin_list_cards_have_display_names`

### IT-31 — `services/api/tests/moderation_context.rs` (15)

- `a_flag_word_never_copies_a_private_message_into_the_queue`
- `author_username_is_current_after_rename`
- `a_private_authors_card_has_no_display_name`
- `closed_item_has_no_context`
- `deleted_content_rows_have_null_links`
- `conversation_message_item_has_only_the_target`
- `item_detail_author_has_no_email`
- `context_names_authors_and_marks_the_target`
- `review_item_has_film_and_rating`
- `message_rows_carry_room_and_kind`
- `open_message_item_has_three_around`
- `queue_list_items_carry_no_messages`
- `review_rows_carry_diary_entry`
- `rows_never_carry_message_texts_of_neighbours`
- `user_role_gets_403_before_anything`

### IT-32 — `services/api/tests/moderation_http.rs` (13)

- `histories_show_the_decision_and_the_reporter_only_reviewed`
- `a_reported_user_reaches_the_queue_with_their_profile`
- `a_report_reaches_the_queue_and_only_staff_read_it`
- `a_decision_closes_the_item_once_and_only_staff_decide`
- `non_staff_gets_403_before_query_errors`
- `report_errors_use_the_error_contract`
- `removing_a_reported_review_and_profile_hides_them_in_profile`
- `suspending_from_the_queue_stops_the_authors_next_request`
- `the_history_routes_follow_the_role_matrix`
- `the_queue_filters_by_kind_and_refuses_unknown_ones`
- `unknown_source_is_422_json`
- `too_many_reports_answer_429`
- `the_queue_routes_follow_the_role_matrix`

### IT-33 — `services/api/tests/moderation_linked_content.rs` (2)

- `stored_links_in_messages_and_events_are_queued_once_their_domain_is_blocked`
- `a_bio_with_a_link_is_queued_and_one_edited_without_it_is_not`

### IT-34 — `services/api/tests/moderation_lists_http.rs` (5)

- `a_word_list_entry_and_a_list_name_are_checked`
- `staff_block_and_unblock_a_domain`
- `a_user_gets_forbidden_on_every_list_route`
- `only_an_admin_changes_flag_only_mode`
- `staff_manage_a_word_list_and_new_reviews_meet_it`

### IT-35 — `services/api/tests/moderation_report_after_block.rs` (4)

- `a_victim_who_blocked_first_can_still_report`
- `a_private_profile_is_reported_by_a_room_member_or_a_match`
- `a_harasser_who_blocks_the_victim_can_still_be_reported`
- `a_user_never_shown_stays_not_found`

### IT-36 — `services/api/tests/moderation_restore.rs` (2)

- `a_staff_members_report_follows_the_browsing_rules`
- `an_admin_restores_a_removed_review_and_profile`

### IT-37 — `services/api/tests/moderation_sources.rs` (1)

- `chat_and_profile_register_their_content_with_moderation`

### IT-38 — `services/api/tests/no_secrets_in_logs.rs` (1)

- `secrets_never_reach_the_logs`

### IT-39 — `services/api/tests/notification_http.rs` (9)

- `every_notification_frame_is_in_the_contract`
- `a_wrong_page_is_a_validation_error`
- `opening_one_and_marking_all_read`
- `answering_a_request_drops_the_bell_count`
- `published_events_become_notifications`
- `a_notification_shows_the_actors_photo_only_when_the_reader_may_see_it`
- `someone_elses_unknown_or_malformed_id_is_not_found`
- `the_list_shows_every_field_and_the_unread_counter`
- `the_unread_filter_leaves_out_read_notifications`

### IT-40 — `services/api/tests/openapi.rs` (5)

- `no_two_areas_define_a_schema_name_differently`
- `every_operation_has_at_most_one_success_status`
- `committed_contract_matches_the_code`
- `serves_the_swagger_ui`
- `serves_the_openapi_document`

### IT-41 — `services/api/tests/photo_store.rs` (1)

- `photos_go_to_the_configured_bucket`

### IT-42 — `services/api/tests/privacy_http.rs` (4)

- `preview_answers_the_stored_levels`
- `an_unknown_level_is_422_and_changes_nothing`
- `privacy_routes_read_and_change_settings`
- `unknown_viewer_is_422_json`

### IT-43 — `services/api/tests/profile_http.rs` (32)

- `a_cached_photo_is_checked_again_on_every_view`
- `a_deleted_entry_can_be_restored_once`
- `a_film_page_shows_the_average_and_the_reviews`
- `a_display_name_and_bio_are_set_checked_and_shown_in_the_lobby`
- `a_hidden_cinema_is_not_found_for_visitors`
- `a_profile_photo_is_uploaded_served_and_removed`
- `a_list_is_built_and_shown_over_http`
- `a_review_passes_the_filter_and_shows_with_its_spoiler_mark`
- `a_streamed_upload_under_the_limits_is_read_and_saved`
- `a_review_shows_the_authors_photo_version_only_with_a_visible_profile`
- `a_user_rates_watchlists_logs_and_a_visitor_sees_it`
- `a_wrong_or_too_large_photo_is_refused_with_the_reason`
- `about_accepts_a_null_display_name`
- `a_suspended_authors_review_is_missing_from_the_film_page`
- `an_upload_over_5_mb_is_refused_streamed_or_declared`
- `an_upload_over_the_photo_limit_is_refused_before_its_body_is_read`
- `an_upload_over_the_write_limit_is_refused_before_its_body_is_read`
- `bad_input_answers_the_usual_error_body`
- `display_name_changes_count_against_the_write_limit`
- `entry_view_answers_owner_and_entry`
- `film_reviews_carry_the_display_name_and_tick`
- `film_states_refuse_more_than_100_ids`
- `setting_the_display_name_needs_a_login`
- `lobby_answers_sections_and_counts`
- `nobody_changes_another_users_diary_entry`
- `profile_writes_are_rate_limited`
- `the_lobby_names_the_owners_user_id`
- `the_lobby_says_whether_the_owner_is_verified`
- `the_shelves_list_each_watched_film_once`
- `the_yearly_statistics_are_shown_over_http`
- `visiting_with_an_invalid_token_is_unauthorized`
- `watchlist_takes_sort_and_unreleased`

### IT-44 — `services/api/tests/protected_routes.rs` (1)

- `every_bearer_route_rejects_requests_without_a_token`

### IT-45 — `services/api/tests/recommendations_http.rs` (10)

- `also_liked_with_an_invalid_token_is_unauthorized`
- `also_liked_for_a_malformed_film_id_is_not_found`
- `also_liked_for_an_unknown_film_is_not_found`
- `because_you_liked_needs_a_token`
- `also_liked_works_without_a_token`
- `for_you_needs_a_token`
- `also_liked_with_a_login_gives_the_same_list`
- `because_you_liked_without_a_model_is_empty`
- `for_you_without_a_model_answers_popular_film_cards`
- `with_a_model_for_you_tells_own_predictions_and_home_gets_a_liked_film`

### IT-46 — `services/api/tests/request_limits.rs` (18)

- `a_large_streamed_body_without_a_type_answers_413`
- `a_slow_body_on_an_ordinary_route_still_ends_after_30_seconds`
- `a_slow_request_answers_503_timeout`
- `a_slow_upload_is_not_cut_at_30_seconds`
- `a_slow_upload_still_ends_after_120_seconds`
- `a_large_body_of_another_type_answers_413`
- `a_json_body_under_the_limit_reaches_the_route`
- `a_spoofed_x_real_ip_from_an_untrusted_peer_gets_no_fresh_budget`
- `a_trusted_proxy_keys_by_x_real_ip`
- `addresses_of_one_ipv6_64_share_a_budget`
- `an_oversized_streamed_json_body_answers_413`
- `an_oversized_json_body_answers_413`
- `a_signed_in_user_behind_an_exhausted_address_gets_429`
- `searches_have_their_own_smaller_budget`
- `the_per_ip_limit_answers_429_with_retry_after`
- `on_demand_film_fetches_are_limited_per_visitor`
- `the_ws_upgrade_counts_per_client_ip`
- `the_photo_upload_keeps_its_own_limit`

### IT-47 — `services/api/tests/screenings_events.rs` (1)

- `leaving_a_room_in_chat_leaves_its_movie_nights`

### IT-48 — `services/api/tests/screenings_http.rs` (11)

- `a_room_moderators_cancel_note_is_422`
- `a_member_plans_a_night_adds_a_film_votes_and_reads_it`
- `a_member_creates_an_event_marks_a_ticket_and_sees_the_ticket_card`
- `a_night_shows_the_photos_the_viewer_may_see`
- `an_event_shows_the_photos_the_viewer_may_see`
- `cancel_with_a_note`
- `my_events_route_answers_a_page`
- `errors_keep_the_error_contract`
- `my_nights_refuses_page_0`
- `my_nights_route_answers_a_page`
- `the_creator_picks_the_film_of_a_night_without_a_yes_vote`

### IT-49 — `services/api/tests/screenings_notices.rs` (1)

- `a_new_night_becomes_a_notification_for_the_other_members`

### IT-50 — `services/api/tests/staging_demo.rs` (8)

- `a_weak_password_or_a_non_admin_is_refused`
- `only_the_staging_server_is_a_target`
- `a_film_missing_from_the_catalogue_leaves_nothing_behind`
- `the_public_seed_password_is_refused`
- `a_demo_account_promoted_on_staging_is_rotated_and_named`
- `a_rerun_changes_the_password_and_ends_the_demo_sessions`
- `the_seeded_decisions_name_the_real_admin`
- `the_demo_accounts_get_the_operators_password_and_no_staff_account`

### IT-51 — `services/api/tests/state_drop.rs` (1)

- `dropping_the_state_frees_every_service`

### IT-52 — `services/api/tests/suspension_http.rs` (7)

- `cookie_proof_needs_site_origin`
- `a_refresh_refused_for_suspension_keeps_the_cookie_for_the_notice`
- `notice_body_is_json`
- `notice_body_is_never_logged`
- `the_next_request_of_a_suspended_user_is_403`
- `notice_route_never_sets_a_cookie`
- `two_proofs_or_none_is_422`

### IT-53 — `services/api/tests/upload_routes.rs` (1)

- `the_upload_routes_are_the_operations_with_a_body_that_is_not_json`

### IT-54 — `services/api/tests/users_http.rs` (8)

- `country_route_answers_me`
- `country_route_answers_422_for_an_unknown_or_malformed_code`
- `me_has_password_changed_at`
- `country_route_needs_a_login`
- `the_contract_lists_the_country_route_and_me_country`
- `rate_limited_check_has_retry_after`
- `missing_username_is_422_json`
- `username_available_is_anonymous`

### IT-55 — `services/api/tests/verification_http.rs` (19)

- `a_link_to_a_blocked_domain_is_refused`
- `a_blocked_link_does_not_use_up_the_days_applications`
- `a_decision_reaches_the_shared_event_bus`
- `a_private_applicants_display_name_is_null`
- `a_second_application_while_one_is_pending_is_refused`
- `a_revoked_blue_tick_shows_as_revoked_and_the_user_may_apply_again`
- `a_rejection_reason_reaches_the_applicant`
- `a_too_long_rejection_reason_is_refused`
- `an_application_is_stored_as_pending_and_shown_to_the_applicant`
- `an_admin_cannot_decide_on_their_own_application`
- `an_admin_approves_and_the_applicant_gets_the_blue_tick`
- `an_invalid_form_names_the_field_and_stores_nothing`
- `my_status_has_no_display_name_field`
- `application_has_display_name`
- `only_admins_reach_the_admin_routes`
- `the_applicant_finds_the_decision_in_their_notifications`
- `the_pending_list_is_paged`
- `unknown_and_malformed_ids_are_not_found`
- `pending_page_has_total`

### IT-56 — `services/api/tests/ws.rs` (13)

- `a_sixth_socket_closes_the_oldest_with_4008`
- `a_suspended_user_is_refused_with_403`
- `a_notification_reaches_the_users_socket_and_reads_follow`
- `a_missing_unknown_or_used_ticket_is_refused_with_401`
- `a_ticket_of_a_session_that_ended_is_refused_with_401`
- `a_ticket_opens_a_socket_that_receives_the_users_frames`
- `a_suspension_closes_every_socket_of_the_user_with_4003`
- `client_text_is_ignored_and_an_oversized_message_closes_the_socket`
- `after_leaving_a_room_the_socket_no_longer_receives_it`
- `closing_from_the_client_unregisters_the_socket`
- `logging_out_everywhere_closes_the_socket_with_4001`
- `missed_events_make_every_socket_reconnect_with_1013`
- `the_socket_receives_the_messages_of_the_users_rooms`
