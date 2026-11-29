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


func _farm_and_buy(sim: Node, key: String, max_steps: int = 3600) -> bool:
	var steps := 0
	while steps < max_steps:
		if sim.buy_upgrade(key):
			return true
		var hud: Dictionary = sim.get_hud_snapshot()
		if float(hud.get("charge", 0.0)) >= 1.0:
			sim.tap()
		sim.step_sim(1.0 / 60.0)
		steps += 1
	return sim.buy_upgrade(key)


func _run_tests() -> void:
	# 1. Assert IdleSim class is registered
	if not _assert_true(ClassDB.class_exists("IdleSim"), "IdleSim class is not registered in ClassDB"):
		return

	# 2. Instantiate IdleSim and verify initial SkyClimb HUD state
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
	if not _assert_true(int(init_hud.get("trampoline_level", -1)) == 0, "Expected initial trampoline_level == 0"):
		sim.free()
		return
	if not _assert_true(int(init_hud.get("auto_pulse_level", -1)) == 0, "Expected initial auto_pulse_level == 0"):
		sim.free()
		return

	# 3. Step 90 frames without tapping -> assert energy == 0.0 and altitude == 0.0
	for _i in range(90):
		sim.step_sim(1.0 / 60.0)
	var rest_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(is_equal_approx(float(rest_hud.get("energy", -1.0)), 0.0), "Expected energy == 0.0 when resting without taps"):
		sim.free()
		return
	if not _assert_true(is_equal_approx(float(rest_hud.get("altitude", -1.0)), 0.0), "Expected altitude == 0.0 when resting without taps"):
		sim.free()
		return

	# 4. Call tap() 4 times -> all succeeded == true, charge drops to 0.0; 5th tap() returns succeeded == false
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

	# 5. Step up to 360 frames until landing -> assert total_bounces >= 1, energy > 0.0, best_altitude > 5.0, charge refilled to 4.0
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
	if not _assert_true(int(landed_hud.get("total_bounces", 0)) >= 1, "Expected total_bounces >= 1 after landing"):
		sim.free()
		return
	if not _assert_true(float(landed_hud.get("energy", 0.0)) > 0.0, "Expected energy > 0.0 after landing"):
		sim.free()
		return
	if not _assert_true(float(landed_hud.get("best_altitude", 0.0)) > 5.0, "Expected best_altitude > 5.0 after 4-pulse climb"):
		sim.free()
		return
	if not _assert_true(is_equal_approx(float(landed_hud.get("charge", -1.0)), 4.0), "Expected charge refilled to 4.0 on landing"):
		sim.free()
		return

	# 6. Farm/buy "trampoline" (trampoline_level == 1), "pulse_charge" (max_charge == 5), and "auto_pulse" (auto_pulse_level == 1)
	if not _assert_true(_farm_and_buy(sim, "trampoline"), "Expected to afford and buy 'trampoline'"):
		sim.free()
		return
	if not _assert_true(_farm_and_buy(sim, "pulse_charge"), "Expected to afford and buy 'pulse_charge'"):
		sim.free()
		return
	if not _assert_true(_farm_and_buy(sim, "auto_pulse"), "Expected to afford and buy 'auto_pulse'"):
		sim.free()
		return

	var upgraded_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(int(upgraded_hud.get("trampoline_level", 0)) == 1, "Expected trampoline_level == 1"):
		sim.free()
		return
	if not _assert_true(int(upgraded_hud.get("max_charge", 0)) == 5, "Expected max_charge == 5"):
		sim.free()
		return
	if not _assert_true(int(upgraded_hud.get("auto_pulse_level", 0)) == 1, "Expected auto_pulse_level == 1"):
		sim.free()
		return

	# Step 360 frames with ZERO manual taps -> assert total_bounces rises and energy_per_sec > 0.0
	var bounces_before := int(upgraded_hud.get("total_bounces", 0))
	for _i in range(360):
		sim.step_sim(1.0 / 60.0)
	var auto_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(int(auto_hud.get("total_bounces", 0)) > bounces_before, "Expected total_bounces to rise with trampoline + auto_pulse"):
		sim.free()
		return
	if not _assert_true(float(auto_hud.get("energy_per_sec", 0.0)) > 0.0, "Expected energy_per_sec > 0.0 with trampoline + auto_pulse"):
		sim.free()
		return

	# 7. Verify save_json() -> reset_sim() -> load_json() round-trip
	var saved_best := float(auto_hud.get("best_altitude", 0.0))
	var saved_json: String = sim.save_json()
	if not _assert_true(not saved_json.is_empty(), "Expected save_json() to be non-empty"):
		sim.free()
		return

	sim.reset_sim()
	var reset_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(int(reset_hud.get("trampoline_level", -1)) == 0, "Expected trampoline_level == 0 after reset_sim()"):
		sim.free()
		return
	if not _assert_true(int(reset_hud.get("auto_pulse_level", -1)) == 0, "Expected auto_pulse_level == 0 after reset_sim()"):
		sim.free()
		return
	if not _assert_true(int(reset_hud.get("max_charge", -1)) == 4, "Expected max_charge == 4 after reset_sim()"):
		sim.free()
		return

	if not _assert_true(sim.load_json(saved_json), "Expected load_json(saved_json) to return true"):
		sim.free()
		return
	var loaded_hud: Dictionary = sim.get_hud_snapshot()
	if not _assert_true(int(loaded_hud.get("trampoline_level", -1)) == 1, "Expected trampoline_level == 1 restored after load_json()"):
		sim.free()
		return
	if not _assert_true(int(loaded_hud.get("auto_pulse_level", -1)) == 1, "Expected auto_pulse_level == 1 restored after load_json()"):
		sim.free()
		return
	if not _assert_true(int(loaded_hud.get("max_charge", -1)) == 5, "Expected max_charge == 5 restored after load_json()"):
		sim.free()
		return
	if not _assert_true(is_equal_approx(float(loaded_hud.get("best_altitude", -1.0)), saved_best), "Expected best_altitude restored after load_json()"):
		sim.free()
		return

	sim.free()

	# 8. Instantiate res://scenes/main.tscn, add to root, await 2 frames, test StoreWindow & playfield tap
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
	if not _assert_true(store_win.get_cards().size() == 5, "Expected 5 upgrade cards inside StoreWindow"):
		main.queue_free()
		return

	var before_energy := float(main_sim.get_hud_snapshot().get("energy", 0.0))
	main._on_playfield_tapped()

	for _f in range(2):
		await process_frame

	var after_hud: Dictionary = main_sim.get_hud_snapshot()
	if not _assert_true(float(after_hud.get("altitude", 0.0)) > 0.0, "Expected altitude > 0.0 after _on_playfield_tapped() and 2 frames"):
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

	main.close_store()
	if not _assert_true(store_win.is_open() == false, "Expected StoreWindow to be closed after close_store()"):
		main.queue_free()
		return

	main.queue_free()
	await process_frame

	print("SMOKE_TEST_PASSED")
	quit(0)
