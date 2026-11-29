class_name HarmonicAudio
extends Node

const MIX_RATE := 22050.0
const BUFFER_LENGTH := 0.08
const MAX_VOICES := 8
const BOUNCE_MIN_INTERVAL_SEC := 0.032

# C major pentatonic across two+ octaves for lush harmonic wall chimes
const PENTATONIC_HZ := [
	261.63, 293.66, 329.63, 392.00, 440.00,
	523.25, 587.33, 659.25, 783.99, 880.00,
	1046.50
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
	_player.volume_db = -6.0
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
	if _muted or not is_instance_valid(_player) or not _player.playing:
		return

	var raw_playback := _player.get_stream_playback()
	if raw_playback == null or not (raw_playback is AudioStreamGeneratorPlayback):
		return
	var playback := raw_playback as AudioStreamGeneratorPlayback

	var frames_available := playback.get_frames_available()
	if frames_available <= 0:
		return

	if _voices.is_empty():
		# Keep buffer fed with silence only if needed? Pushing nothing outputs silence cleanly,
		# and keeps CPU usage near zero when idle.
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
			if age >= duration:
				_voices.remove_at(v_idx)
				continue

			var freq: float = v["freq"]
			var phase: float = v["phase"]
			var amp: float = v["amp"]
			var decay: float = v["decay"]
			var harmonic_mix: float = v["harmonic_mix"]

			var attack := minf(1.0, age / 0.006)
			var env := attack * exp(-age * decay)
			var wave := sin(phase) + harmonic_mix * sin(phase * 2.0) * exp(-age * (decay * 1.45))
			sample += wave * amp * env

			v["phase"] = fmod(phase + TAU * freq * inv_rate, TAU)
			v["age"] = age + inv_rate

		# Soft-clip limiter prevents any clipping with multiple simultaneous voices
		sample = tanh(sample * 0.85) * 0.65
		playback.push_frame(Vector2(sample, sample))


func set_muted(muted: bool) -> void:
	_muted = muted
	if _muted:
		_voices.clear()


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
	var amp := lerpf(0.14, 0.24, clampf(spd / 1.4, 0.0, 1.0))
	var harmonic := lerpf(0.18, 0.36, clampf(spd / 1.5, 0.0, 1.0))

	_spawn_voice(freq, amp, 0.38, 9.5, harmonic, 0.0)


func play_tap() -> void:
	if _muted:
		return
	# Lush glassy cosmic chord (root + fifth + octave shimmer)
	_spawn_voice(196.00, 0.20, 0.55, 6.2, 0.22, 0.0)
	_spawn_voice(293.66, 0.14, 0.48, 7.2, 0.20, 0.012)
	_spawn_voice(392.00, 0.11, 0.45, 8.0, 0.26, 0.025)


func play_upgrade() -> void:
	if _muted:
		return
	# Crisp ascending pentatonic chime
	_spawn_voice(523.25, 0.18, 0.34, 9.0, 0.24, 0.0)
	_spawn_voice(659.25, 0.17, 0.36, 8.5, 0.24, 0.055)
	_spawn_voice(783.99, 0.19, 0.44, 7.5, 0.28, 0.110)


func _spawn_voice(
	freq: float,
	amp: float,
	duration: float,
	decay: float,
	harmonic_mix: float,
	delay: float
) -> void:
	if _voices.size() >= MAX_VOICES:
		_voices.pop_front()
	_voices.append({
		"freq": freq,
		"phase": 0.0,
		"amp": amp,
		"age": 0.0,
		"duration": duration,
		"decay": decay,
		"harmonic_mix": harmonic_mix,
		"delay": delay,
	})
