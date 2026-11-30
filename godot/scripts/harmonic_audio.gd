class_name HarmonicAudio
extends Node

const MIX_RATE := 22050.0
const BUFFER_LENGTH := 0.08
const MAX_VOICES := 12
const BOUNCE_MIN_INTERVAL_SEC := 0.045
const VOICE_FADEOUT_SEC := 0.014

# Warm C major pentatonic across two octaves
const PENTATONIC_HZ := [
	220.00, 261.63, 293.66, 329.63, 392.00,
	440.00, 523.25, 587.33, 659.25, 783.99,
]

var _player: AudioStreamPlayer
var _muted: bool = false
var _voices: Array[Dictionary] = []
var _last_bounce_time_sec: float = -10.0
var _elapsed_sec: float = 0.0


func _ready() -> void:
	var gen := AudioStreamGenerator.new()
	gen.mix_rate = MIX_RATE
	gen.buffer_length = BUFFER_LENGTH

	_player = AudioStreamPlayer.new()
	_player.name = "SynthPlayer"
	_player.stream = gen
	_player.volume_db = -8.5
	add_child(_player)
	if AudioServer.get_driver_name() != "Dummy":
		_player.play()


func _exit_tree() -> void:
	_voices.clear()
	if is_instance_valid(_player):
		if _player.playing:
			_player.stop()
		_player.stream = null


func _process(delta: float) -> void:
	_elapsed_sec += delta
	if not is_instance_valid(_player) or not _player.playing:
		return

	var raw_playback := _player.get_stream_playback()
	if raw_playback == null or not (raw_playback is AudioStreamGeneratorPlayback):
		return
	var playback := raw_playback as AudioStreamGeneratorPlayback

	var frames_available := playback.get_frames_available()
	if frames_available <= 0:
		return

	# Always feed silent frames when idle or muted to prevent buffer-underrun clicks
	if _muted or _voices.is_empty():
		for _i in range(frames_available):
			playback.push_frame(Vector2.ZERO)
		return

	var inv_rate := 1.0 / MIX_RATE
	for _i in range(frames_available):
		var sample := 0.0
		for v_idx in range(_voices.size() - 1, -1, -1):
			var v := _voices[v_idx]
			var delay: float = v["delay"]
			if delay > 0.0:
				v["delay"] = delay - inv_rate
				continue

			var age: float = v["age"]
			var duration: float = v["duration"]
			var fade_rem: float = v["fade_out"]
			if age >= duration:
				_voices.remove_at(v_idx)
				continue

			var fade_gain := 1.0
			if fade_rem >= 0.0:
				fade_rem -= inv_rate
				if fade_rem <= 0.0:
					_voices.remove_at(v_idx)
					continue
				v["fade_out"] = fade_rem
				fade_gain = clampf(fade_rem / VOICE_FADEOUT_SEC, 0.0, 1.0)

			var freq: float = v["freq"]
			var phase: float = v["phase"]
			var amp: float = v["amp"]
			var decay: float = v["decay"]
			var harmonic_mix: float = v["harmonic_mix"]
			var attack_sec: float = v["attack"]

			var attack := minf(1.0, age / maxf(attack_sec, 0.002))
			var env := attack * exp(-age * decay) * fade_gain
			var wave := sin(phase) + harmonic_mix * sin(phase * 2.0) * exp(-age * (decay * 1.6))
			sample += wave * amp * env

			v["phase"] = fmod(phase + TAU * freq * inv_rate, TAU)
			v["age"] = age + inv_rate

		# Smooth soft-clip limiter
		sample = tanh(sample * 0.80) * 0.60
		playback.push_frame(Vector2(sample, sample))


func set_muted(muted: bool) -> void:
	_muted = muted
	if _muted:
		for v in _voices:
			if float(v["fade_out"]) < 0.0:
				v["fade_out"] = VOICE_FADEOUT_SEC


func is_muted() -> bool:
	return _muted


func play_bounce(norm_pos: float, speed_ratio: float) -> void:
	if _muted:
		return
	if _elapsed_sec - _last_bounce_time_sec < BOUNCE_MIN_INTERVAL_SEC:
		return
	_last_bounce_time_sec = _elapsed_sec

	var clamped_pos := clampf(norm_pos, 0.0, 1.0)
	var note_idx := clampi(int(round(clamped_pos * float(PENTATONIC_HZ.size() - 1))), 0, PENTATONIC_HZ.size() - 1)
	var freq: float = PENTATONIC_HZ[note_idx]
	var spd := clampf(speed_ratio, 0.35, 1.8)
	var amp := lerpf(0.11, 0.19, clampf(spd / 1.4, 0.0, 1.0))
	var harmonic := lerpf(0.08, 0.18, clampf(spd / 1.5, 0.0, 1.0))

	_spawn_voice(freq, amp, 0.38, 8.5, harmonic, 0.0, 0.010)


func play_tap() -> void:
	if _muted:
		return
	# Warm, velvety lo-fi 2-voice sine pluck (smooth on rapid clicks)
	_spawn_voice(220.00, 0.16, 0.42, 7.2, 0.10, 0.0, 0.010)
	_spawn_voice(329.63, 0.10, 0.36, 8.2, 0.08, 0.010, 0.012)


func play_upgrade() -> void:
	if _muted:
		return
	# Gentle ascending pastel chime
	_spawn_voice(392.00, 0.14, 0.36, 8.2, 0.12, 0.0, 0.010)
	_spawn_voice(523.25, 0.14, 0.38, 7.8, 0.12, 0.055, 0.010)
	_spawn_voice(659.25, 0.15, 0.46, 7.0, 0.14, 0.110, 0.010)


func _spawn_voice(
	freq: float,
	amp: float,
	duration: float,
	decay: float,
	harmonic_mix: float,
	delay: float,
	attack: float = 0.008
) -> void:
	var active_count := 0
	for v in _voices:
		if float(v["fade_out"]) < 0.0:
			active_count += 1
	if active_count >= MAX_VOICES:
		for v in _voices:
			if float(v["fade_out"]) < 0.0:
				v["fade_out"] = VOICE_FADEOUT_SEC
				break
	_voices.append({
		"freq": freq,
		"phase": 0.0,
		"amp": amp,
		"age": 0.0,
		"duration": duration,
		"decay": decay,
		"harmonic_mix": harmonic_mix,
		"delay": delay,
		"attack": attack,
		"fade_out": -1.0,
	})
