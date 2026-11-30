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
	if not _assert_true(is_equal_approx(float(init_hud.get("charge", -1.0)), 4.0), "Expected initial charge == 4.0"):
		sim.free()
		return
	if not _assert_true(int(init_hud.get("max_charge", -1)) == 4, "Expected initial max_charge == 4"):
		sim.free()
		return
	if not _assert_true(int(init_hud.get("zone_index", -1)) == 0, "Expected initial zone_index == 0"):
		sim.free()
		return
	if not _assert_true(bool(init_hud.get("can_prestige", true)) == false, "Expected initial can_prestige == false"):
		sim.free()
		return
	if not _assert_true(sim.get_upgrades().size() == 8, "Expected 8 run upgrades"):
		sim.free()
		return
	if not _assert_true(sim.get_prestige_upgrades().size() == 5, "Expected 5 prestige upgrades"):
		sim.free()
		return
	if not _assert_true(sim.get_milestones().size() == 10, "Expected 10 permanent milestones"):
		sim.free()
		return
	if not _assert_true(sim.get_sky_rings().size() == 16, "Expected 16 floating sky rings"):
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

	# 2. Manual tap climb, charge exhaustion (4 succeed, 5th fails), landing refills charge
	for i in range(4):
		var pulse: Dictionary = sim.tap()
		if not _assert_true(bool(pulse.get("succeeded", false)), "Expected tap #%d to succeed" % (i + 1)):
			sim.free()
			return
	var post_4_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(is_equal_approx(float(post_4_hud.get("charge", -1.0)), 0.0), "Expected charge == 0.0 after 4 taps"):
		sim.free()
		return
	var empty_pulse: Dictionary = sim.tap()
	if not _assert_true(not bool(empty_pulse.get("succeeded", true)), "Expected 5th tap() with 0 charge to return succeeded == false"):
		sim.free()
		return

	var landed := false
	var saw_ring := false
	for _i in range(360):
		var step_res: Dictionary = sim.step_sim(1.0 / 60.0)
		if not (step_res.get("rings", []) as Array).is_empty():
			saw_ring = true
		var landings: Array = step_res.get("landings", [])
		if not landings.is_empty():
			landed = true
			break
	if not _assert_true(saw_ring, "Expected orb to pass through 25m Sky Ring on 4-tap climb"):
		sim.free()
		return
	if not _assert_true(landed, "Expected orb to land within 360 frames"):
		sim.free()
		return

	var landed_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(is_equal_approx(float(landed_hud.get("charge", -1.0)), 4.0), "Expected charge refilled to 4.0 on landing"):
		sim.free()
		return

	# 3. Buy "trampoline" -> tap to launch -> assert coupled elastic dip & crisp rebound
	if not _assert_true(_farm_and_buy(sim, "trampoline"), "Expected to afford and buy 'trampoline'"):
		sim.free()
		return

	# Launch cleanly with taps so the orb lands on the trampoline, dips in sync, and rebounds
	for _t in range(3):
		sim.tap()

	var rebounded_on_trampoline := false
	for _i in range(600):
		var step_res: Dictionary = sim.step_sim(1.0 / 60.0)
		var landings: Array = step_res.get("landings", [])
		if not landings.is_empty():
			rebounded_on_trampoline = true
			break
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

	# 4. Buy "booster_rocket" -> trigger catapult -> assert rocket_burn_remaining > 0.0 & zone unlock past 50m
	if not _assert_true(_farm_and_buy(sim, "booster_rocket"), "Expected to afford and buy 'booster_rocket'"):
		sim.free()
		return
	if not _assert_true(int(sim.get_hud_snapshot().get("booster_rocket_level", 0)) >= 1, "Expected booster_rocket_level >= 1"):
		sim.free()
		return

	# Ensure orb is airborne so it lands and catapults with Booster Rocket ignition
	var pre_rocket_hud: Dictionary = sim.get_hud_snapshot()
	if float(pre_rocket_hud.get("altitude", 0.0)) <= 0.01 and float(pre_rocket_hud.get("velocity_y", 0.0)) <= 0.01:
		sim.tap()

	var saw_rocket_burn := false
	var saw_zone_unlock := false
	for _i in range(1800):
		var step_res: Dictionary = sim.step_sim(1.0 / 60.0)
		var hud: Dictionary = sim.get_hud_snapshot()
		if float(hud.get("rocket_burn_remaining", 0.0)) > 0.0:
			saw_rocket_burn = true
		var zone_unlocks: Array = step_res.get("zone_unlocks", [])
		if not zone_unlocks.is_empty():
			saw_zone_unlock = true
		if saw_rocket_burn and saw_zone_unlock and int(hud.get("zone_index", 0)) >= 1:
			break
		if float(hud.get("charge", 0.0)) >= 1.0 and float(hud.get("velocity_y", 0.0)) > 0.0:
			sim.tap()

	if not _assert_true(saw_rocket_burn, "Expected rocket_burn_remaining > 0.0 after catapult with Booster Rocket"):
		sim.free()
		return
	if not _assert_true(saw_zone_unlock, "Expected zone_unlocks event when climbing past 50m"):
		sim.free()
		return
	var zone_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(int(zone_hud.get("zone_index", 0)) >= 1, "Expected zone_index >= 1 after unlocking Sunset Cloudline"):
		sim.free()
		return

	# 5. Climb past 500m, trigger prestige, buy "warp_thrust", verify Save v4 round-trip
	var climb_steps := 0
	while climb_steps < 6000:
		var hud: Dictionary = sim.get_hud_snapshot()
		if bool(hud.get("can_prestige", false)) and int(hud.get("pending_prestige_shards", 0)) >= 2:
			break
		for up_key in ["booster_rocket", "tap_thrust", "impact_value", "pulse_charge", "auto_pulse"]:
			sim.buy_upgrade(up_key)
		if float(hud.get("charge", 0.0)) >= 1.0:
			sim.tap()
		sim.step_sim(1.0 / 20.0)
		climb_steps += 1

	var ready_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(bool(ready_hud.get("can_prestige", false)), "Expected can_prestige == true after climbing past 500m"):
		sim.free()
		return
	if not _assert_true(int(ready_hud.get("pending_prestige_shards", 0)) >= 1, "Expected pending_prestige_shards >= 1"):
		sim.free()
		return

	var earned_shards: int = sim.trigger_prestige()
	if not _assert_true(earned_shards >= 1, "Expected trigger_prestige() to award >= 1 shard"):
		sim.free()
		return

	var post_prestige_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(int(post_prestige_hud.get("starlight_shards", 0)) >= 1, "Expected starlight_shards >= 1 after prestige"):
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
	if not _assert_true(store_win.get_cards().size() == 8, "Expected 8 run upgrade cards inside StoreWindow"):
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

	store_win.set_tab("prestige")
	if not _assert_true(store_win.get_active_tab() == "prestige", "Expected active tab == 'prestige' after set_tab('prestige')"):
		main.queue_free()
		return
	if not _assert_true(store_win.get_prestige_cards().size() == 5, "Expected 5 prestige cards inside StoreWindow"):
		main.queue_free()
		return
	if not _assert_true(store_win.get_prestige_button() != null, "Expected PrestigeButton inside StoreWindow"):
		main.queue_free()
		return

	store_win.set_tab("milestones")
	if not _assert_true(store_win.get_active_tab() == "milestones", "Expected active tab == 'milestones'"):
		main.queue_free()
		return
	if not _assert_true(store_win.get_milestone_count() == 10, "Expected 10 milestone cards inside StoreWindow"):
		main.queue_free()
		return

	store_win.set_tab("upgrades")
	if not _assert_true(store_win.get_active_tab() == "upgrades", "Expected active tab == 'upgrades' after switching back"):
		main.queue_free()
		return

	var before_energy := float(main_sim.get_hud_snapshot().get("energy", 0.0))
	for _tap_i in range(4):
		main._on_playfield_tapped()

	var arena_view := main.find_child("ArenaView", true, false) as ArenaView
	if not _assert_true(arena_view != null, "Could not find ArenaView in main scene"):
		main.queue_free()
		return

	# Step through climb and verify camera tracks smoothly and orb NEVER leaves visible playfield!
	var saw_camera_track := false
	for _f in range(40):
		await process_frame
		var play_rect := arena_view.get_playfield_rect()
		var orb_y := arena_view.get_orb_screen_y()
		if not _assert_true(orb_y > play_rect.position.y and orb_y < play_rect.end.y, "Expected orb_y (%f) strictly inside playfield [%f, %f]" % [orb_y, play_rect.position.y, play_rect.end.y]):
			main.queue_free()
			return
		if arena_view.get_camera_altitude() > 0.5:
			saw_camera_track = true

	if not _assert_true(saw_camera_track, "Expected smooth tracking camera to lift above 0m during 4-tap climb"):
		main.queue_free()
		return

	var after_hud: Dictionary = main_sim.get_hud_snapshot()
	if not _assert_true(float(after_hud.get("altitude", 0.0)) > 0.0, "Expected altitude > 0.0 after _on_playfield_tapped()"):
		main.queue_free()
		return
	if not _assert_true(float(after_hud.get("energy", 0.0)) > before_energy, "Expected energy to increase after _on_playfield_tapped()"):
		main.queue_free()
		return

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

	main.queue_free()
	await process_frame

	var orphans := int(Performance.get_monitor(Performance.OBJECT_ORPHAN_NODE_COUNT))
	if not _assert_true(orphans == 0, "Expected 0 orphan nodes after teardown, got %d" % orphans):
		return

	print("SMOKE_TEST_PASSED")
	quit(0)
