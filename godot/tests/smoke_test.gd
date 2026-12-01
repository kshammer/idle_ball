extends SceneTree


func _initialize() -> void:
	call_deferred("_run_tests")


func _fail(reason: String) -> void:
	printerr("FAIL: " + reason)
	quit(1)


func _assert_true(cond: bool, reason: String) -> bool:
	if not cond:
		_fail(reason)
		return false
	return true


func _farm_and_buy(sim: Node, key: String, max_steps: int = 4800) -> bool:
	var steps := 0
	while steps < max_steps:
		if sim.buy_upgrade(key):
			return true
		var hud: Dictionary = sim.get_hud_snapshot()
		if float(hud.get("charge", 0.0)) >= 1.0:
			sim.tap()
		sim.step_sim(1.0 / 30.0)
		steps += 1
	return sim.buy_upgrade(key)


func _run_tests() -> void:
	# 1. Assert IdleSim class is registered and check initial state
	if not _assert_true(ClassDB.class_exists("IdleSim"), "IdleSim class is not registered in ClassDB"):
		return

	var sim: Node = ClassDB.instantiate("IdleSim")
	if not _assert_true(sim != null, "Failed to instantiate IdleSim"):
		return

	var init_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(String(init_hud.get("chamber_mode", "")) == "SkyClimb", "Expected initial chamber_mode == 'SkyClimb'"):
		sim.free()
		return
	if not _assert_true(is_equal_approx(float(init_hud.get("altitude", -1.0)), 0.0), "Expected initial altitude == 0.0"):
		sim.free()
		return
	if not _assert_true(is_equal_approx(float(init_hud.get("charge", -1.0)), 5.0), "Expected initial charge == 5.0 (4 base + 1 Pulse Core)"):
		sim.free()
		return
	if not _assert_true(int(init_hud.get("max_charge", -1)) == 5, "Expected initial max_charge == 5"):
		sim.free()
		return
	if not _assert_true(String(init_hud.get("active_core_key", "")) == "pulse", "Expected initial active_core_key == 'pulse'"):
		sim.free()
		return
	if not _assert_true(int(init_hud.get("zone_index", -1)) == 0, "Expected initial zone_index == 0"):
		sim.free()
		return
	if not _assert_true(bool(init_hud.get("can_prestige", true)) == false, "Expected initial can_prestige == false"):
		sim.free()
		return
	if not _assert_true(sim.get_upgrades().size() == 10, "Expected 10 run upgrades"):
		sim.free()
		return
	if not _assert_true(sim.get_prestige_upgrades().size() == 6, "Expected 6 prestige upgrades"):
		sim.free()
		return
	if not _assert_true(sim.get_milestones().size() == 10, "Expected 10 permanent milestones"):
		sim.free()
		return
	if not _assert_true(sim.get_sky_rings().size() == 16, "Expected 16 floating sky rings"):
		sim.free()
		return
	if not _assert_true(sim.get_flight_cores().size() == 3, "Expected 3 swappable Flight Cores"):
		sim.free()
		return
	if not _assert_true(sim.get_void_relics().size() == 4, "Expected 4 Void Relics"):
		sim.free()
		return
	if not _assert_true(sim.get_challenges().size() == 6, "Expected 6 Cosmic Challenges"):
		sim.free()
		return

	# Step 90 frames without tapping -> assert energy == 0.0 and altitude == 0.0
	for _i in range(90):
		sim.step_sim(1.0 / 60.0)
	var rest_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(is_equal_approx(float(rest_hud.get("energy", -1.0)), 0.0), "Expected energy == 0.0 when resting without taps"):
		sim.free()
		return
	if not _assert_true(is_equal_approx(float(rest_hud.get("altitude", -1.0)), 0.0), "Expected altitude == 0.0 when resting without taps"):
		sim.free()
		return

	# 2. Manual tap climb, charge exhaustion (5 succeed with Pulse Core, 6th fails), landing refills charge
	for i in range(5):
		var pulse: Dictionary = sim.tap()
		if not _assert_true(bool(pulse.get("succeeded", false)), "Expected tap #%d to succeed" % (i + 1)):
			sim.free()
			return
	var post_5_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(is_equal_approx(float(post_5_hud.get("charge", -1.0)), 0.0), "Expected charge == 0.0 after 5 taps"):
		sim.free()
		return
	var empty_pulse: Dictionary = sim.tap()
	if not _assert_true(not bool(empty_pulse.get("succeeded", true)), "Expected 6th tap() with 0 charge to return succeeded == false"):
		sim.free()
		return

	var landed := false
	for _i in range(360):
		var step_res: Dictionary = sim.step_sim(1.0 / 60.0)
		var landings: Array = step_res.get("landings", [])
		if not landings.is_empty():
			landed = true
			break
	if not _assert_true(landed, "Expected orb to land within 360 frames"):
		sim.free()
		return

	var landed_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(is_equal_approx(float(landed_hud.get("charge", -1.0)), 5.0), "Expected charge refilled to 5.0 on landing"):
		sim.free()
		return

	# Verify grounded opening balance: 1 bounce cannot immediately buy Trampoline (75)
	if not _assert_true(not sim.buy_upgrade("trampoline"), "Expected balanced opening to not afford trampoline on bounce #1"):
		sim.free()
		return

	# 3. Farm & buy "tap_thrust" + "trampoline" -> assert coupled elastic dip, Sky Ring & crisp rebound
	if not _assert_true(_farm_and_buy(sim, "tap_thrust", 6000), "Expected to afford and buy 'tap_thrust'"):
		sim.free()
		return
	if not _assert_true(_farm_and_buy(sim, "trampoline", 9000), "Expected to afford and buy 'trampoline'"):
		sim.free()
		return

	# Bounce a couple times with taps so trampoline chains climb smoothly past the 25m Sky Ring
	var rebounded_on_trampoline := false
	var saw_ring := false
	for _i in range(900):
		var cur_hud: Dictionary = sim.get_hud_snapshot()
		if float(cur_hud.get("charge", 0.0)) >= 1.0 and (float(cur_hud.get("velocity_y", 0.0)) >= 0.0 or float(cur_hud.get("altitude", 0.0)) <= 0.01):
			sim.tap()
		var step_res: Dictionary = sim.step_sim(1.0 / 60.0)
		if not (step_res.get("rings", []) as Array).is_empty():
			saw_ring = true
		var landings: Array = step_res.get("landings", [])
		if not landings.is_empty():
			rebounded_on_trampoline = true
			if saw_ring:
				break
	if not _assert_true(saw_ring, "Expected orb to pass through 25m Sky Ring with trampoline + thrust"):
		sim.free()
		return
	if not _assert_true(rebounded_on_trampoline, "Expected orb landing after buying trampoline"):
		sim.free()
		return

	# Verify coupled elastic compression (~68ms) where orb bottom stays 1:1 synced with band flex
	var saw_synced_dip := false
	var saw_crisp_launch := false
	for _i in range(15):
		sim.step_sim(1.0 / 60.0)
		var c_hud: Dictionary = sim.get_hud_snapshot()
		var contact := float(c_hud.get("trampoline_contact", 0.0))
		var flex := float(c_hud.get("trampoline_flex", 0.0))
		if contact > 0.05:
			saw_synced_dip = true
			if not _assert_true(absf(flex - contact) < 0.001, "Expected trampoline_flex (%f) == trampoline_contact (%f) during dip" % [flex, contact]):
				sim.free()
				return
		if saw_synced_dip and float(c_hud.get("velocity_y", 0.0)) > 0.0:
			saw_crisp_launch = true
			if not _assert_true(float(c_hud.get("squash_x", 1.0)) < 1.0, "Expected squash_x < 1.0 (vertical stretch) right off trampoline"):
				sim.free()
				return
			break
	if not _assert_true(saw_synced_dip, "Expected coupled trampoline_contact dip on landing"):
		sim.free()
		return
	if not _assert_true(saw_crisp_launch, "Expected crisp upward launch immediately after coupled dip"):
		sim.free()
		return

	# 4. Verify Flight Core swap, late-game upgrades, 2.5km Prestige gate, and Save v5 round-trip
	if not _assert_true(sim.set_flight_core("slam"), "Expected set_flight_core('slam') to return true"):
		sim.free()
		return
	if not _assert_true(String(sim.get_hud_snapshot().get("active_core_key", "")) == "slam", "Expected active_core_key == 'slam'"):
		sim.free()
		return

	# Load a verified mid/late-game v5 snapshot to test Booster Rocket, Stage-2, 2.5km Prestige & Shard shop fast
	var late_save := '{"version":5,"chamber_mode":"SkyClimb","energy":500000000.0,"total_energy":500000000.0,"total_bounces":40,"best_altitude":3200.0,"run_best_altitude":3200.0,"run_total_energy":500000000.0,"trampoline":4,"tap_thrust":6,"pulse_charge":4,"impact_value":5,"auto_pulse":3,"booster_rocket":3,"stage_two_booster":1,"orbital_drones":2,"kinetic_capacitor":1,"stage_three_warp":1,"starlight_shards":0,"prestige_count":0,"warp_thrust":0,"starlight_yield":0,"hyper_core":0,"meteor_mastery":0,"auto_buyer":0,"ring_resonance":0,"auto_buyer_enabled":false,"active_core":"Slam","perfect_bounces_total":2,"total_rings_collected":10,"best_streak":6,"best_meteor_mult":1.8,"unlocked_milestones":[],"last_saved_unix_secs":1700000000,"last_eps_snapshot":5000.0}'
	if not _assert_true(sim.load_json(late_save), "Expected load_json(late_save) to succeed"):
		sim.free()
		return

	var ready_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(bool(ready_hud.get("can_prestige", false)), "Expected can_prestige == true at 3.2km (>= 2.5km gate)"):
		sim.free()
		return
	if not _assert_true(int(ready_hud.get("pending_prestige_shards", 0)) >= 2, "Expected pending_prestige_shards >= 2 at 3.2km"):
		sim.free()
		return

	var earned_shards: int = sim.trigger_prestige()
	if not _assert_true(earned_shards >= 2, "Expected trigger_prestige() to award >= 2 shards"):
		sim.free()
		return

	var post_prestige_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(int(post_prestige_hud.get("starlight_shards", 0)) >= 2, "Expected starlight_shards >= 2 after prestige"):
		sim.free()
		return
	if not _assert_true(int(post_prestige_hud.get("prestige_count", 0)) == 1, "Expected prestige_count == 1 after prestige"):
		sim.free()
		return
	if not _assert_true(sim.buy_prestige_upgrade("warp_thrust"), "Expected to afford and buy 'warp_thrust' prestige upgrade"):
		sim.free()
		return

	var saved_shards := int(sim.get_hud_snapshot().get("starlight_shards", -1))
	var saved_zone := int(sim.get_hud_snapshot().get("zone_index", -1))
	var saved_json: String = sim.save_json_at(1700000000)
	if not _assert_true(not saved_json.is_empty(), "Expected save_json_at() to be non-empty"):
		sim.free()
		return

	sim.reset_sim()
	if not _assert_true(int(sim.get_hud_snapshot().get("prestige_count", -1)) == 0, "Expected prestige_count == 0 after reset_sim()"):
		sim.free()
		return
	if not _assert_true(sim.load_json(saved_json), "Expected load_json(saved_json) to return true"):
		sim.free()
		return
	# Verify offline earnings API returns clean report dictionary
	var offline_rep: Dictionary = sim.claim_offline_earnings(1700001800)
	if not _assert_true(offline_rep.has("energy_gained") and offline_rep.has("elapsed_secs"), "Expected claim_offline_earnings() report keys"):
		sim.free()
		return

	var restored_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(int(restored_hud.get("prestige_count", -1)) == 1, "Expected prestige_count == 1 restored after load_json()"):
		sim.free()
		return
	if not _assert_true(int(restored_hud.get("starlight_shards", -1)) == saved_shards, "Expected starlight_shards restored after load_json()"):
		sim.free()
		return
	if not _assert_true(int(restored_hud.get("zone_index", -1)) == saved_zone, "Expected zone_index restored after load_json()"):
		sim.free()
		return

	var restored_warp := false
	for pu in sim.get_prestige_upgrades():
		if String(pu.get("key", "")) == "warp_thrust" and int(pu.get("level", 0)) == 1:
			restored_warp = true
	if not _assert_true(restored_warp, "Expected warp_thrust level == 1 restored after load_json()"):
		sim.free()
		return

	# 5b. Verify Milestone 7: Cosmic Fold (1Mm+), Echo Orb Void Relic, Challenge start/exit & Astral Beacon
	var m7_save := '{"version":5,"chamber_mode":"SkyClimb","energy":1e15,"total_energy":1e15,"total_bounces":50,"best_altitude":2000000.0,"run_best_altitude":2000000.0,"run_total_energy":1e15,"trampoline":5,"tap_thrust":8,"pulse_charge":5,"impact_value":6,"auto_pulse":4,"booster_rocket":4,"stage_two_booster":2,"orbital_drones":3,"kinetic_capacitor":2,"stage_three_warp":2,"starlight_shards":10,"prestige_count":2,"warp_thrust":1,"starlight_yield":1,"hyper_core":0,"meteor_mastery":1,"auto_buyer":0,"ring_resonance":1,"auto_buyer_enabled":false,"active_core":"Pulse","perfect_bounces_total":5,"total_rings_collected":25,"best_streak":10,"best_meteor_mult":2.0,"unlocked_milestones":[],"last_saved_unix_secs":1700000000,"last_eps_snapshot":1e9}'
	if not _assert_true(sim.load_json(m7_save), "Expected load_json(m7_save) to succeed"):
		sim.free()
		return
	if not _assert_true(bool(sim.get_hud_snapshot().get("can_cosmic_fold", false)), "Expected can_cosmic_fold == true at 2Mm"):
		sim.free()
		return
	if not _assert_true(sim.build_astral_beacon_stage(), "Expected Stage 1 Astral Beacon build to succeed at 1e15 Energy"):
		sim.free()
		return
	if not _assert_true(int(sim.get_hud_snapshot().get("astral_beacon_stage", 0)) == 1, "Expected astral_beacon_stage == 1"):
		sim.free()
		return
	var earned_prisms: int = sim.trigger_cosmic_fold()
	if not _assert_true(earned_prisms >= 1, "Expected trigger_cosmic_fold() to award >= 1 Void Prism"):
		sim.free()
		return
	# Smoke Check 1 (M9): Cosmic Fold anti-exploit, lifetime stats preservation, & SI Gm/Tm formatting
	var post_fold_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(not bool(post_fold_hud.get("can_cosmic_fold", true)), "Expected can_cosmic_fold == false immediately after Cosmic Fold"):
		sim.free()
		return
	if not _assert_true(int(post_fold_hud.get("lifetime_bounces", 0)) >= 50, "Expected lifetime_bounces >= 50 preserved across Cosmic Fold"):
		sim.free()
		return
	if not _assert_true(int(post_fold_hud.get("lifetime_prestiges", 0)) >= 2, "Expected lifetime_prestiges >= 2 preserved across Cosmic Fold"):
		sim.free()
		return
	if not _assert_true(String(sim.format_altitude(1e10)) == "10.00Gm", "Expected format_altitude(1e10) == '10.00Gm'"):
		sim.free()
		return
	if not _assert_true(String(sim.format_altitude(2.5e12)) == "2.50Tm", "Expected format_altitude(2.5e12) == '2.50Tm'"):
		sim.free()
		return

	if not _assert_true(sim.buy_void_relic("echo_orb"), "Expected to afford and buy 'echo_orb' Void Relic"):
		sim.free()
		return
	if not _assert_true(int(sim.get_hud_snapshot().get("echo_orb_level", 0)) == 1, "Expected echo_orb_level == 1"):
		sim.free()
		return
	if not _assert_true(sim.start_challenge("single_charge"), "Expected start_challenge('single_charge') to succeed"):
		sim.free()
		return
	if not _assert_true(int(sim.get_hud_snapshot().get("max_charge", 0)) == 1, "Expected SingleCharge challenge to lock max_charge == 1"):
		sim.free()
		return
	sim.exit_challenge()
	if not _assert_true(String(sim.get_hud_snapshot().get("active_challenge_key", "x")) == "", "Expected exit_challenge() to clear active challenge"):
		sim.free()
		return

	# Smoke Check 2 (M9): Pre-Impact Perfect Bounce Buffer & triggered_pulses bridge
	var tramp_save := '{"version":5,"chamber_mode":"SkyClimb","energy":500.0,"total_energy":500.0,"total_bounces":5,"best_altitude":30.0,"run_best_altitude":30.0,"run_total_energy":500.0,"trampoline":1,"tap_thrust":1,"pulse_charge":0,"impact_value":1,"auto_pulse":0,"booster_rocket":0,"starlight_shards":0,"prestige_count":0,"warp_thrust":0,"starlight_yield":0,"hyper_core":0,"meteor_mastery":0}'
	if not _assert_true(sim.load_json(tramp_save), "Expected load_json(tramp_save) to succeed"):
		sim.free()
		return
	for _t in range(5):
		sim.tap()
	var buffered_pre_impact := false
	var saw_triggered_perfect := false
	for _s in range(360):
		var cur_h: Dictionary = sim.get_hud_snapshot()
		var eta := float(cur_h.get("trampoline_impact_eta", -1.0))
		if not buffered_pre_impact and eta > 0.0 and eta <= 0.085:
			var buf_ev: Dictionary = sim.tap()
			if not _assert_true(bool(buf_ev.get("succeeded", false)), "Expected pre-impact buffered tap to succeed even at 0 charge"):
				sim.free()
				return
			buffered_pre_impact = true
		var sr: Dictionary = sim.step_sim(1.0 / 60.0)
		var tps: Array = sr.get("triggered_pulses", [])
		for tp in tps:
			if bool(tp.get("succeeded", false)) and bool(tp.get("is_perfect", false)):
				saw_triggered_perfect = true
		if saw_triggered_perfect:
			break
	if not _assert_true(buffered_pre_impact and saw_triggered_perfect, "Expected pre-impact buffer to fire Perfect Bounce via triggered_pulses"):
		sim.free()
		return

	# Smoke Check 3 (M9): Starlight Comet deterministic spawn & collect_comet() bridge
	var saw_comet := false
	for _c in range(500):
		sim.step_sim(0.1)
		if bool(sim.get_hud_snapshot().get("comet_active", false)):
			saw_comet = true
			break
	if not _assert_true(saw_comet, "Expected Starlight Comet to spawn during active play"):
		sim.free()
		return
	var comet_res: Dictionary = sim.collect_comet()
	if not _assert_true(bool(comet_res.get("collected", false)) and not String(comet_res.get("label", "")).is_empty(), "Expected collect_comet() to succeed with popup label"):
		sim.free()
		return

	# Smoke Check 4 (M9): Daily Resonance check-in streak bridge & duplicate-claim guard
	var day_ts := 20000 * 86400 + 3600
	var d_before: Dictionary = sim.get_daily_status(day_ts)
	if not _assert_true(bool(d_before.get("can_claim", false)) and int(d_before.get("next_day", 0)) == 1, "Expected Day 1 Daily Resonance claimable"):
		sim.free()
		return
	var d_claim: Dictionary = sim.claim_daily_reward(day_ts)
	if not _assert_true(bool(d_claim.get("claimed", false)) and int(d_claim.get("day_number", 0)) == 1, "Expected claim_daily_reward() to claim Day 1"):
		sim.free()
		return
	var d_dup: Dictionary = sim.claim_daily_reward(day_ts)
	if not _assert_true(not bool(d_dup.get("claimed", true)), "Expected duplicate same-day Daily Resonance claim to be blocked"):
		sim.free()
		return

	# Smoke Check 1 (M10): Cosmic Bounties 3 distinct slots & claim flow
	var bounties: Array = sim.get_bounties()
	if not _assert_true(bounties.size() == 3, "Expected 3 active Cosmic Bounties"):
		sim.free()
		return
	var b_kinds := {}
	for b in bounties:
		b_kinds[String(b.get("kind_key", ""))] = true
	if not _assert_true(b_kinds.size() == 3, "Expected 3 distinct Cosmic Bounty kinds"):
		sim.free()
		return
	var ready_bounty_save := '{"version":5,"chamber_mode":"SkyClimb","energy":1000.0,"total_energy":1000.0,"total_bounces":10,"best_altitude":50.0,"run_best_altitude":50.0,"run_total_energy":1000.0,"trampoline":1,"tap_thrust":1,"pulse_charge":0,"impact_value":1,"auto_pulse":0,"booster_rocket":0,"starlight_shards":0,"prestige_count":0,"warp_thrust":0,"starlight_yield":0,"hyper_core":0,"meteor_mastery":0,"active_bounties":[{"id":1,"kind":"LandBounces","target":5.0,"progress":5.0,"ready_notified":true}]}'
	if not _assert_true(sim.load_json(ready_bounty_save), "Expected load_json(ready_bounty_save) to succeed"):
		sim.free()
		return
	var b_claim: Dictionary = sim.claim_bounty(0)
	if not _assert_true(bool(b_claim.get("claimed", false)) and int(b_claim.get("bounties_completed_total", 0)) == 1, "Expected claim_bounty(0) to succeed and increment bounties_completed_total"):
		sim.free()
		return

	# Smoke Check 2 (M10): Orb Skins & Trail Styles gating & equip
	sim.reset_sim()
	if not _assert_true(sim.get_orb_skins().size() == 6 and sim.get_trail_styles().size() == 4, "Expected 6 Orb Skins and 4 Trail Styles"):
		sim.free()
		return
	if not _assert_true(not sim.equip_orb_skin("sakura_bloom"), "Expected locked 'sakura_bloom' skin to reject equip at 0m"):
		sim.free()
		return
	sim.set_supporter_pack_owned(true)
	if not _assert_true(sim.equip_orb_skin("void_eclipse") and sim.equip_trail_style("prism_helix"), "Expected Supporter Pack to unlock all skins & trails"):
		sim.free()
		return
	var cos_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(String(cos_hud.get("active_orb_skin_key", "")) == "void_eclipse" and String(cos_hud.get("active_trail_style_key", "")) == "prism_helix", "Expected equipped skin & trail keys in HUD snapshot"):
		sim.free()
		return
	if not _assert_true(int(cos_hud.get("max_research_slots", 0)) == 2, "Expected Supporter Pack to grant +1 base Research Lab slot (2)"):
		sim.free()
		return

	# Smoke Check 1 (M11): Aurora Thermal Updrafts bridge & once-per-arc event
	var updraft_save := '{"version":5,"chamber_mode":"SkyClimb","energy":50000.0,"total_energy":50000.0,"total_bounces":15,"best_altitude":80.0,"run_best_altitude":80.0,"run_total_energy":50000.0,"trampoline":2,"tap_thrust":5,"pulse_charge":4,"impact_value":2,"auto_pulse":1,"booster_rocket":1,"starlight_shards":30,"prestige_count":1,"warp_thrust":1,"starlight_yield":0,"hyper_core":0,"meteor_mastery":0}'
	if not _assert_true(sim.load_json(updraft_save), "Expected load_json(updraft_save) to succeed"):
		sim.free()
		return
	for _u_tap in range(5):
		sim.tap()
	var saw_updraft_ev := false
	for _u_step in range(300):
		var u_res: Dictionary = sim.step_sim(1.0 / 60.0)
		var u_arr: Array = u_res.get("updrafts", [])
		for u in u_arr:
			if float(u.get("energy_gained", 0.0)) > 0.0:
				saw_updraft_ev = true
		if saw_updraft_ev:
			break
	if not _assert_true(saw_updraft_ev and sim.get_hud_snapshot().has("in_updraft"), "Expected Aurora Updraft burst event and 'in_updraft' HUD key"):
		sim.free()
		return

	# Smoke Check 2 (M11): Starlight Constellations bridge (6 items, buy & persist)
	if not _assert_true(sim.get_constellations().size() == 6, "Expected 6 Starlight Constellations"):
		sim.free()
		return
	if not _assert_true(sim.buy_constellation("lyra") and sim.buy_constellation("cygnus"), "Expected to buy 'lyra' (5★) and 'cygnus' (12★) constellations with 30 shards"):
		sim.free()
		return
	if not _assert_true(int(sim.get_hud_snapshot().get("unlocked_constellation_count", 0)) == 2, "Expected unlocked_constellation_count == 2"):
		sim.free()
		return

	sim.free()

	# 6. Instantiate res://scenes/main.tscn, test Store tabs, Prestige UI, playfield tap, and close
	var packed := load("res://scenes/main.tscn") as PackedScene
	if not _assert_true(packed != null, "Failed to load res://scenes/main.tscn"):
		return
	var main := packed.instantiate()
	if not _assert_true(main != null, "Failed to instantiate main.tscn"):
		return
	root.add_child(main)

	for _f in range(2):
		await process_frame

	var main_sim: Node = main.get_sim()
	if not _assert_true(main_sim != null, "main.get_sim() returned null"):
		main.queue_free()
		return

	var store_win: StoreWindow = main.get_store_window()
	if not _assert_true(store_win != null, "main.get_store_window() returned null"):
		main.queue_free()
		return
	if not _assert_true(store_win.is_open() == false, "Expected StoreWindow to start closed"):
		main.queue_free()
		return

	main.open_store()
	if not _assert_true(store_win.is_open() == true, "Expected StoreWindow to be open after open_store()"):
		main.queue_free()
		return
	if not _assert_true(store_win.get_cards().size() == 10, "Expected 10 run upgrade cards inside StoreWindow"):
		main.queue_free()
		return
	if not _assert_true(store_win.get_active_tab() == "upgrades", "Expected active tab to default to 'upgrades'"):
		main.queue_free()
		return

	store_win.set_bulk_mode(10)
	if not _assert_true(store_win.get_bulk_mode() == 10, "Expected bulk mode == 10"):
		main.queue_free()
		return
	store_win.set_bulk_mode(0)
	if not _assert_true(store_win.get_bulk_mode() == 0, "Expected bulk mode == 0 (MAX)"):
		main.queue_free()
		return
	store_win.set_bulk_mode(1)

	store_win.set_tab("lab")
	if not _assert_true(store_win.get_active_tab() == "lab", "Expected active tab == 'lab'"):
		main.queue_free()
		return
	if not _assert_true(store_win.get_research_count() == 10, "Expected 10 real-time research cards inside LAB tab"):
		main.queue_free()
		return
	if not _assert_true(store_win.get_daily_claim_button() != null, "Expected DailyClaimButton inside LAB tab"):
		main.queue_free()
		return

	store_win.set_tab("prestige")
	if not _assert_true(store_win.get_active_tab() == "prestige", "Expected active tab == 'prestige' after set_tab('prestige')"):
		main.queue_free()
		return
	if not _assert_true(store_win.get_prestige_cards().size() == 6, "Expected 6 prestige cards inside StoreWindow"):
		main.queue_free()
		return
	if not _assert_true(store_win.get_constellation_count() == 6, "Expected 6 Starlight Constellation rows inside PRESTIGE tab"):
		main.queue_free()
		return
	if not _assert_true(store_win.get_void_relic_cards().size() == 4, "Expected 4 void relic cards inside StoreWindow"):
		main.queue_free()
		return
	if not _assert_true(store_win.get_prestige_button() != null and store_win.get_cosmic_fold_button() != null, "Expected PrestigeButton and CosmicFoldButton inside StoreWindow"):
		main.queue_free()
		return

	store_win.set_tab("milestones")
	if not _assert_true(store_win.get_active_tab() == "milestones", "Expected active tab == 'milestones'"):
		main.queue_free()
		return
	if not _assert_true(store_win.get_bounty_count() == 3, "Expected 3 Cosmic Bounty rows at top of GOALS tab"):
		main.queue_free()
		return
	if not _assert_true(store_win.get_challenge_count() == 6, "Expected 6 challenge rows inside GOALS tab"):
		main.queue_free()
		return
	if not _assert_true(store_win.get_beacon_button() != null, "Expected AstralBeaconButton inside GOALS tab"):
		main.queue_free()
		return
	if not _assert_true(store_win.get_milestone_count() == 10, "Expected 10 milestone cards inside StoreWindow"):
		main.queue_free()
		return

	store_win.set_tab("upgrades")
	if not _assert_true(store_win.get_active_tab() == "upgrades", "Expected active tab == 'upgrades' after switching back"):
		main.queue_free()
		return

	# Verify Dedicated Store Filters (ALL | AFFORDABLE | FLIGHT | ROCKETS | IDLE)
	store_win.set_upgrade_filter("flight")
	if not _assert_true(store_win.get_upgrade_filter() == "flight" and store_win.get_visible_card_count() == 4, "Expected FLIGHT filter to show 4 cards, got %d" % store_win.get_visible_card_count()):
		main.queue_free()
		return
	store_win.set_upgrade_filter("rockets")
	if not _assert_true(store_win.get_upgrade_filter() == "rockets" and store_win.get_visible_card_count() == 3, "Expected ROCKETS filter to show 3 cards, got %d" % store_win.get_visible_card_count()):
		main.queue_free()
		return
	store_win.set_upgrade_filter("idle")
	if not _assert_true(store_win.get_upgrade_filter() == "idle" and store_win.get_visible_card_count() == 3, "Expected IDLE filter to show 3 cards, got %d" % store_win.get_visible_card_count()):
		main.queue_free()
		return
	store_win.set_upgrade_filter("affordable")
	if not _assert_true(store_win.get_upgrade_filter() == "affordable" and store_win.get_visible_card_count() >= 0 and store_win.get_visible_card_count() <= 10, "Expected AFFORDABLE filter count in 0..10"):
		main.queue_free()
		return
	store_win.set_upgrade_filter("all")
	if not _assert_true(store_win.get_upgrade_filter() == "all" and store_win.get_visible_card_count() == 10, "Expected ALL filter to show 10 cards, got %d" % store_win.get_visible_card_count()):
		main.queue_free()
		return

	var before_energy := float(main_sim.get_hud_snapshot().get("energy", 0.0))
	for _tap_i in range(5):
		main._on_playfield_tapped()

	var arena_view := main.find_child("ArenaView", true, false) as ArenaView
	if not _assert_true(arena_view != null, "Could not find ArenaView in main scene"):
		main.queue_free()
		return

	for _f in range(6):
		await process_frame
		var play_rect := arena_view.get_playfield_rect()
		var orb_y := arena_view.get_orb_screen_y()
		if not _assert_true(orb_y > play_rect.position.y and orb_y < play_rect.end.y, "Expected orb_y (%f) strictly inside playfield" % orb_y):
			main.queue_free()
			return

	var after_hud: Dictionary = main_sim.get_hud_snapshot()
	if not _assert_true(float(after_hud.get("altitude", 0.0)) > 0.0, "Expected altitude > 0.0 after _on_playfield_tapped()"):
		main.queue_free()
		return
	if not _assert_true(float(after_hud.get("energy", 0.0)) > before_energy, "Expected energy to increase after _on_playfield_tapped()"):
		main.queue_free()
		return

	# Now verify Calm Sky-Follow Camera:
	# camera follows orb smoothly up into the sky (_camera_alt_m > 10m),
	# orb stays strictly inside playfield, and _view_span_m NEVER shrinks/pumps during descent!
	var rocket_save := '{"version":5,"chamber_mode":"SkyClimb","energy":100000.0,"total_energy":100000.0,"total_bounces":20,"best_altitude":100.0,"run_best_altitude":100.0,"run_total_energy":100000.0,"trampoline":2,"tap_thrust":4,"pulse_charge":2,"impact_value":2,"auto_pulse":1,"booster_rocket":2,"stage_two_booster":0,"orbital_drones":0,"kinetic_capacitor":0,"stage_three_warp":0,"starlight_shards":0,"prestige_count":0,"warp_thrust":0,"starlight_yield":0,"hyper_core":0,"meteor_mastery":0,"auto_buyer":0,"ring_resonance":0,"auto_buyer_enabled":false,"active_core":"Pulse","perfect_bounces_total":0,"total_rings_collected":0,"best_streak":0,"best_meteor_mult":1.0,"unlocked_milestones":[],"completed_challenges":["afk_ascent"],"last_saved_unix_secs":0,"last_eps_snapshot":0.0}'
	main_sim.load_json(rocket_save)
	arena_view.clear_effects()
	for _tap_i in range(4):
		main._on_playfield_tapped()

	var max_view_span := 0.0
	var max_cam_alt := 0.0
	var saw_sky_follow := false
	var saw_descent_steady := false
	for _f in range(240):
		main._process(1.0 / 30.0)
		var play_rect := arena_view.get_playfield_rect()
		var orb_y := arena_view.get_orb_screen_y()
		if not _assert_true(orb_y > play_rect.position.y and orb_y < play_rect.end.y, "Expected orb_y (%f) strictly inside playfield [%f, %f]" % [orb_y, play_rect.position.y, play_rect.end.y]):
			main.queue_free()
			return
		var cam_alt := arena_view.get_camera_altitude()
		if cam_alt > max_cam_alt:
			max_cam_alt = cam_alt
		if cam_alt > 10.0:
			saw_sky_follow = true
		var cur_span := arena_view.get_view_span()
		if cur_span > max_view_span:
			max_view_span = cur_span
		var cur_h: Dictionary = main_sim.get_hud_snapshot()
		if saw_sky_follow and float(cur_h.get("velocity_y", 0.0)) < -1.0:
			if not _assert_true(cur_span >= max_view_span - 0.001, "Expected view_span (%f) NOT to shrink/pump on descent (max was %f)" % [cur_span, max_view_span]):
				main.queue_free()
				return
			saw_descent_steady = true
			break
	await process_frame

	if not _assert_true(saw_sky_follow, "Expected Calm Sky-Follow camera to climb > 10.0m during rocket climb (got max %f)" % max_cam_alt):
		main.queue_free()
		return
	if not _assert_true(saw_descent_steady, "Expected to observe steady non-shrinking view_span during descent"):
		main.queue_free()
		return

	# Verify completed challenge "DONE ★" button is disabled so clicking cannot wipe the run
	main._refresh_ui()
	store_win.set_tab("milestones")
	var done_ch_btn := store_win.get_challenge_button(0)
	if not _assert_true(done_ch_btn != null and done_ch_btn.text == "DONE ★" and done_ch_btn.disabled, "Expected completed challenge 'DONE ★' button to be disabled"):
		main.queue_free()
		return
	store_win.set_tab("upgrades")

	# Verify AFFORDABLE filter with 100k energy shows > 0 cards and matches affordable_count
	store_win.set_upgrade_filter("affordable")
	if not _assert_true(store_win.get_visible_card_count() > 0, "Expected AFFORDABLE filter to show > 0 cards with 100k Energy"):
		main.queue_free()
		return
	store_win.set_upgrade_filter("all")

	after_hud = main_sim.get_hud_snapshot()

	var energy_label := main.find_child("EnergyLabel", true, false) as Label
	if not _assert_true(energy_label != null, "Could not find EnergyLabel in main scene"):
		main.queue_free()
		return
	var expected_text := String(after_hud.get("energy_formatted", ""))
	if not _assert_true(energy_label.text == expected_text, "Expected EnergyLabel.text ('%s') == '%s'" % [energy_label.text, expected_text]):
		main.queue_free()
		return

	var zone_label := main.find_child("ZoneLabel", true, false) as Label
	if not _assert_true(zone_label != null and not zone_label.text.is_empty(), "Could not find populated ZoneLabel in main scene"):
		main.queue_free()
		return

	main.close_store()
	if not _assert_true(store_win.is_open() == false, "Expected StoreWindow to be closed after close_store()"):
		main.queue_free()
		return

	# 7. Verify Milestone 8: SettingsWindow (4 Themes, 3 Synths, Base64 Save Export/Import)
	var settings_win: Control = main.get_settings_window()
	if not _assert_true(settings_win != null, "Expected SettingsWindow in main scene"):
		main.queue_free()
		return
	main.open_settings()
	if not _assert_true(settings_win.is_open(), "Expected SettingsWindow open after open_settings()"):
		main.queue_free()
		return
	if not _assert_true(settings_win.get_orb_skin_button_count() == 6 and settings_win.get_trail_style_button_count() == 4, "Expected 6 Orb Skin and 4 Trail Style picker buttons in SettingsWindow"):
		main.queue_free()
		return

	# Smoke Check 3 (M10): StoreServices bridge (headless-safe) & Supporter Pack purchase flow
	var services: Node = main.get_store_services()
	if not _assert_true(services != null and not services.is_native_billing_available(), "Expected StoreServices attached and native billing false in headless mode"):
		main.queue_free()
		return
	main._on_supporter_purchase_requested()
	if not _assert_true(bool(main_sim.get_hud_snapshot().get("supporter_pack_owned", false)), "Expected Supporter Pack purchase flow to activate entitlement"):
		main.queue_free()
		return

	# Smoke Check 3 (M11): Procedural Lo-Fi Ambient Pad toggle & headless safety
	var audio_node: HarmonicAudio = main.get_audio()
	if not _assert_true(audio_node != null and audio_node.is_ambient_enabled(), "Expected HarmonicAudio ambient pad enabled by default"):
		main.queue_free()
		return
	main._on_ambient_toggled(false)
	if not _assert_true(not audio_node.is_ambient_enabled(), "Expected ambient pad disabled after _on_ambient_toggled(false)"):
		main.queue_free()
		return
	main._on_ambient_toggled(true)
	audio_node.set_altitude_mood(0.5)

	# Verify Reduced Motion toggle in SettingsWindow wires cleanly to ArenaView
	settings_win.set_reduced_motion(true, true)
	if not _assert_true(settings_win.is_reduced_motion() and arena_view.is_reduced_motion(), "Expected Reduced Motion ON in SettingsWindow and ArenaView"):
		main.queue_free()
		return
	settings_win.set_reduced_motion(false, true)
	if not _assert_true(not settings_win.is_reduced_motion() and not arena_view.is_reduced_motion(), "Expected Reduced Motion OFF in SettingsWindow and ArenaView"):
		main.queue_free()
		return

	# Smoke Check 4 (M11): App Store vector icon asset present
	if not _assert_true(FileAccess.file_exists("res://icon.svg"), "Expected res://icon.svg app icon asset to exist"):
		main.queue_free()
		return
	for t_id in range(4):
		settings_win.set_active_theme(t_id, true)
		if not _assert_true(settings_win.get_active_theme() == t_id, "Expected active theme == %d" % t_id):
			main.queue_free()
			return
	for s_id in range(3):
		settings_win.set_active_synth(s_id, true)
		if not _assert_true(settings_win.get_active_synth() == s_id, "Expected active synth == %d" % s_id):
			main.queue_free()
			return
	settings_win.set_active_theme(0, true)
	settings_win.set_active_synth(0, true)

	# Base64 export & import round-trip
	main._on_save_export_requested()
	var code_input := settings_win.find_child("SaveCodeInput", true, false) as LineEdit
	if not _assert_true(code_input != null and not code_input.text.is_empty(), "Expected exported Base64 save code"):
		main.queue_free()
		return
	var exported_code := code_input.text
	main_sim.reset_sim()
	main._on_save_import_requested(exported_code)
	if not _assert_true(float(main_sim.get_hud_snapshot().get("best_altitude", 0.0)) >= 100.0, "Expected Base64 import to restore best_altitude >= 100m"):
		main.queue_free()
		return
	main.close_settings()
	if not _assert_true(not settings_win.is_open(), "Expected SettingsWindow closed after close_settings()"):
		main.queue_free()
		return

	# Smoke Check 5 (M9): Combined Overdrive + Cosmic Event HUD label & notification counts
	main_sim.activate_overdrive(7200.0)
	main._refresh_ui()
	var event_label := main.find_child("CosmicEventLabel", true, false) as Label
	var ev_hud: Dictionary = main_sim.get_hud_snapshot()
	var expected_ev_name := String(ev_hud.get("cosmic_event_name", "")).to_upper()
	if not _assert_true(event_label != null and event_label.text.contains("+50%") and event_label.text.contains(expected_ev_name), "Expected CosmicEventLabel ('%s') to show BOTH Overdrive and '%s'" % [event_label.text if event_label != null else "", expected_ev_name]):
		main.queue_free()
		return

	# Smoke Check 6 (M9): Active Challenge Pill & Safe-Area Insets in headless mode
	main._apply_safe_area_insets()
	main_sim.start_challenge("heavy_gravity")
	await process_frame
	if not _assert_true(String(main_sim.get_hud_snapshot().get("active_challenge_name", "")) == "Heavy Gravity", "Expected active_challenge_name == 'Heavy Gravity' for playfield pill"):
		main.queue_free()
		return
	main_sim.exit_challenge()

	# Smoke Check 7: SmoothScrollContainer — clicks never scroll and drags stop immediately on release
	root.size = Vector2i(540, 960)
	main.open_store()
	store_win.set_tab("upgrades")
	store_win.set_upgrade_filter("all")
	main._refresh_ui()
	await process_frame
	await process_frame
	var up_scroll: ScrollContainer = store_win.find_child("UpgradeScroll", true, false) as ScrollContainer
	if not _assert_true(up_scroll != null, "Expected UpgradeScroll in StoreWindow"):
		main.queue_free()
		return
	var s_rect := up_scroll.get_global_rect()
	var s_xform := root.get_final_transform()
	var p_click := s_xform * (s_rect.position + Vector2(s_rect.size.x * 0.35, 220.0))
	up_scroll.scroll_vertical = 0
	await process_frame
	# Click with 4px micro-jitter -> must stay at 0 both at release and 15 frames later
	var mb_d := InputEventMouseButton.new()
	mb_d.button_index = MOUSE_BUTTON_LEFT
	mb_d.pressed = true
	mb_d.position = p_click
	mb_d.global_position = p_click
	Input.parse_input_event(mb_d)
	await process_frame
	var mm_j := InputEventMouseMotion.new()
	mm_j.button_mask = MOUSE_BUTTON_MASK_LEFT
	mm_j.position = p_click + Vector2(0, -4.0)
	mm_j.global_position = mm_j.position
	mm_j.relative = Vector2(0, -4.0)
	Input.parse_input_event(mm_j)
	await process_frame
	var mb_u := InputEventMouseButton.new()
	mb_u.button_index = MOUSE_BUTTON_LEFT
	mb_u.pressed = false
	mb_u.position = p_click + Vector2(0, -4.0)
	mb_u.global_position = mb_u.position
	Input.parse_input_event(mb_u)
	for _sf in range(15):
		await process_frame
	if not _assert_true(up_scroll.scroll_vertical == 0, "Expected 0 scroll after click+jitter, got %d" % up_scroll.scroll_vertical):
		main.queue_free()
		return
	# Deliberate drag 50px -> scrolls directly and stops dead on release (0 post-release drift)
	Input.parse_input_event(mb_d)
	await process_frame
	var mm_drag := InputEventMouseMotion.new()
	mm_drag.button_mask = MOUSE_BUTTON_MASK_LEFT
	mm_drag.position = p_click + Vector2(0, -50.0)
	mm_drag.global_position = mm_drag.position
	mm_drag.relative = Vector2(0, -50.0)
	Input.parse_input_event(mm_drag)
	await process_frame
	var scroll_at_drag := up_scroll.scroll_vertical
	mb_u.position = p_click + Vector2(0, -50.0)
	mb_u.global_position = mb_u.position
	Input.parse_input_event(mb_u)
	for _sf in range(15):
		await process_frame
	if not _assert_true(scroll_at_drag > 0 and up_scroll.scroll_vertical == scroll_at_drag, "Expected drag to scroll (%d) and stop cleanly on release (got %d)" % [scroll_at_drag, up_scroll.scroll_vertical]):
		main.queue_free()
		return
	main.close_store()

	# Smoke Check 8: Resizing to wide/maximized/narrow windows keeps playfield & modals centered and bounded
	for test_sz in [Vector2i(1920, 1080), Vector2i(800, 600), Vector2i(400, 900), Vector2i(540, 960)]:
		root.size = test_sz
		await process_frame
		await process_frame
		if not _assert_true(arena_view.size.x >= 900.0 and arena_view.size.x <= 1040.0 and arena_view.size.y >= 1000.0, "Expected centered bounded arena_view at %s, got %s" % [str(test_sz), str(arena_view.size)]):
			main.queue_free()
			return
		var store_modal := store_win.find_child("StorePanel", true, false) as Control
		if store_modal != null:
			if not _assert_true(store_modal.size.x >= 800.0 and store_modal.size.x <= 1040.0, "Expected bounded StorePanel width at %s, got %f" % [str(test_sz), store_modal.size.x]):
				main.queue_free()
				return

	main.queue_free()
	await process_frame

	var orphans := int(Performance.get_monitor(Performance.OBJECT_ORPHAN_NODE_COUNT))
	if not _assert_true(orphans == 0, "Expected 0 orphan nodes after teardown, got %d" % orphans):
		return

	print("SMOKE_TEST_PASSED")
	quit(0)
