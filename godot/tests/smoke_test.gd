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


func _run_tests() -> void:
	# 1. Assert IdleSim class is registered
	if not _assert_true(ClassDB.class_exists("IdleSim"), "IdleSim class is not registered in ClassDB"):
		return

	# 2. Instantiate IdleSim and verify initial VerticalBounce HUD state
	var sim: Node = ClassDB.instantiate("IdleSim")
	if not _assert_true(sim != null, "Failed to instantiate IdleSim"):
		return

	var init_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(int(init_hud.get("ball_count", -1)) == 1, "Expected initial ball_count == 1"):
		sim.free()
		return
	if not _assert_true(int(init_hud.get("trampoline_level", -1)) == 0, "Expected initial trampoline_level == 0"):
		sim.free()
		return
	if not _assert_true(int(init_hud.get("enclosure_level", -1)) == 0, "Expected initial enclosure_level == 0"):
		sim.free()
		return
	if not _assert_true(is_equal_approx(float(init_hud.get("energy", -1.0)), 0.0), "Expected initial energy == 0.0"):
		sim.free()
		return
	if not _assert_true(String(init_hud.get("chamber_mode", "")) == "VerticalBounce", "Expected initial chamber_mode == 'VerticalBounce'"):
		sim.free()
		return

	# 3. Step 120 frames with no taps: ball stays resting on floor, energy remains 0.0
	for _i in range(120):
		sim.step_sim(1.0 / 60.0)
	var rest_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(is_equal_approx(float(rest_hud.get("energy", -1.0)), 0.0), "Expected energy == 0.0 when resting with no taps"):
		sim.free()
		return

	# 4. Tap once and step 120 frames: verify energy > 1.0 and total_bounces >= 1
	var shock: Dictionary = sim.tap(0.5, 0.5)
	if not _assert_true(float(shock.get("radius", 0.0)) > 0.0, "Expected tap shockwave radius > 0.0"):
		sim.free()
		return
	if not _assert_true(float(shock.get("energy_gained", 0.0)) > 0.0, "Expected tap energy_gained > 0.0"):
		sim.free()
		return
	for _i in range(120):
		sim.step_sim(1.0 / 60.0)
	var post_tap_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(float(post_tap_hud.get("energy", 0.0)) > 1.0, "Expected energy > 1.0 after tap + floor bounce"):
		sim.free()
		return
	if not _assert_true(int(post_tap_hud.get("total_bounces", 0)) >= 1, "Expected total_bounces >= 1 after tap + fall"):
		sim.free()
		return

	# 5. Tap until energy >= 10.0, verify affordable_count >= 1, buy "trampoline", step 300 frames with ZERO taps
	var safety_taps := 0
	while float(sim.get_hud_snapshot().get("energy", 0.0)) < 10.0 and safety_taps < 60:
		sim.tap(0.5, 0.5)
		safety_taps += 1
	var pre_tramp_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(float(pre_tramp_hud.get("energy", 0.0)) >= 10.0, "Expected energy >= 10.0"):
		sim.free()
		return
	if not _assert_true(int(pre_tramp_hud.get("affordable_count", 0)) >= 1, "Expected affordable_count >= 1 when energy >= 10.0"):
		sim.free()
		return
	if not _assert_true(sim.buy_upgrade("trampoline"), "Expected buy_upgrade('trampoline') to return true"):
		sim.free()
		return

	var after_tramp_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(int(after_tramp_hud.get("trampoline_level", 0)) == 1, "Expected trampoline_level == 1"):
		sim.free()
		return
	var bounces_before_auto := int(after_tramp_hud.get("total_bounces", 0))

	for _i in range(300):
		sim.step_sim(1.0 / 60.0)
	var auto_hud: Dictionary = sim.get_hud_snapshot()
	var bounces_after_auto := int(auto_hud.get("total_bounces", 0))
	if not _assert_true(bounces_after_auto > bounces_before_auto + 1, "Expected total_bounces to increase significantly via trampoline auto-bounce"):
		sim.free()
		return
	if not _assert_true(float(auto_hud.get("energy_per_sec", 0.0)) > 0.0, "Expected energy_per_sec > 0.0 with active trampoline"):
		sim.free()
		return

	# 6. Afford & buy "enclosure" Lv 1 (60) and Lv 2 (160) -> verify ceiling & side walls, step 180 frames
	safety_taps = 0
	while float(sim.get_hud_snapshot().get("energy", 0.0)) < 60.0 and safety_taps < 120:
		sim.tap(0.5, 0.5)
		sim.step_sim(1.0 / 60.0)
		safety_taps += 1
	if not _assert_true(sim.buy_upgrade("enclosure"), "Expected buy_upgrade('enclosure') Lv 1 to return true"):
		sim.free()
		return

	safety_taps = 0
	while float(sim.get_hud_snapshot().get("energy", 0.0)) < 160.0 and safety_taps < 240:
		sim.tap(0.5, 0.5)
		sim.step_sim(1.0 / 60.0)
		safety_taps += 1
	if not _assert_true(sim.buy_upgrade("enclosure"), "Expected buy_upgrade('enclosure') Lv 2 to return true"):
		sim.free()
		return

	var box_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(bool(box_hud.get("has_ceiling", false)), "Expected has_ceiling == true at enclosure Lv 2"):
		sim.free()
		return
	if not _assert_true(bool(box_hud.get("has_side_walls", false)), "Expected has_side_walls == true at enclosure Lv 2"):
		sim.free()
		return
	if not _assert_true(int(box_hud.get("enclosure_level", 0)) == 2, "Expected enclosure_level == 2"):
		sim.free()
		return

	var box_bounces_before := int(box_hud.get("total_bounces", 0))
	for _i in range(180):
		sim.step_sim(1.0 / 60.0)
	var box_bounces_after := int(sim.get_hud_snapshot().get("total_bounces", 0))
	if not _assert_true(box_bounces_after > box_bounces_before, "Expected bounces to continue cleanly inside Full Box"):
		sim.free()
		return

	# 7. Afford & buy "spawn_ball" -> assert get_ball_count() == 2
	safety_taps = 0
	while float(sim.get_hud_snapshot().get("energy", 0.0)) < 35.0 and safety_taps < 80:
		sim.tap(0.5, 0.5)
		safety_taps += 1
	if not _assert_true(sim.buy_upgrade("spawn_ball"), "Expected buy_upgrade('spawn_ball') to return true"):
		sim.free()
		return
	if not _assert_true(sim.get_ball_count() == 2, "Expected get_ball_count() == 2 after buying spawn_ball"):
		sim.free()
		return

	# 8. Verify save_json() -> reset_sim() -> load_json(saved) restores trampoline_level == 1, enclosure_level == 2, ball_count == 2
	var saved_json: String = sim.save_json()
	if not _assert_true(not saved_json.is_empty(), "Expected save_json() to be non-empty"):
		sim.free()
		return

	sim.reset_sim()
	var reset_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(int(reset_hud.get("trampoline_level", -1)) == 0, "Expected trampoline_level == 0 after reset_sim()"):
		sim.free()
		return
	if not _assert_true(int(reset_hud.get("enclosure_level", -1)) == 0, "Expected enclosure_level == 0 after reset_sim()"):
		sim.free()
		return
	if not _assert_true(sim.get_ball_count() == 1, "Expected ball_count == 1 after reset_sim()"):
		sim.free()
		return

	if not _assert_true(sim.load_json(saved_json), "Expected load_json(saved_json) to return true"):
		sim.free()
		return
	var loaded_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(int(loaded_hud.get("trampoline_level", -1)) == 1, "Expected trampoline_level == 1 restored after load_json()"):
		sim.free()
		return
	if not _assert_true(int(loaded_hud.get("enclosure_level", -1)) == 2, "Expected enclosure_level == 2 restored after load_json()"):
		sim.free()
		return
	if not _assert_true(sim.get_ball_count() == 2, "Expected ball_count == 2 restored after load_json()"):
		sim.free()
		return

	sim.free()

	# 9. Instantiate res://scenes/main.tscn, add to root, await 2 frames, test StoreWindow & tap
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
	if not _assert_true(store_win.is_open() == false, "Expected store window to be closed initially"):
		main.queue_free()
		return

	main.open_store()
	if not _assert_true(store_win.is_open() == true, "Expected store window to be open after open_store()"):
		main.queue_free()
		return
	if not _assert_true(store_win.get_cards().size() == 5, "Expected 5 upgrade cards inside StoreWindow"):
		main.queue_free()
		return

	var before_energy := float(main_sim.get_hud_snapshot().get("energy", 0.0))
	main._on_chamber_tapped(0.5, 0.5)

	var after_hud: Dictionary = main_sim.get_hud_snapshot()
	var after_energy := float(after_hud.get("energy", 0.0))
	if not _assert_true(after_energy > before_energy, "Expected main sim energy to increase after _on_chamber_tapped"):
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

	main.close_store()
	if not _assert_true(store_win.is_open() == false, "Expected store window to be closed after close_store()"):
		main.queue_free()
		return

	main.queue_free()
	await process_frame

	print("SMOKE_TEST_PASSED")
	quit(0)
