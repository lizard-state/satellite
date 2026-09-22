extends Node3D

var dungeon_model: DungeonModel = DungeonModel.new()
var dirty = false

var tweens: Array[Tween] = []


func _ready() -> void:
	dungeon_model.push_creature(CreatureSnapshot.new())


func _process(_delta: float) -> void:
	if len(dungeon_model.log) > 0:
		dirty = true

	if len(dungeon_model.log) > 0:
		# var popped =
		dungeon_model.log.pop_front()

		# TODO: The only action implemented is step to the right.
		var tween = $Creature.create_tween()
		tween.tween_property($Creature, "position", $Creature.position + Vector3.RIGHT, 0.1)
		tween.play()
		tweens.append(tween)

	if dirty and len(dungeon_model.log) == 0 and !self.is_animating():
		force_sync()


func is_animating() -> bool:
	if self.tweens.any(func(tween): return tween.is_running()):
		return true

	self.tweens.clear()
	return false


func force_sync():
	dirty = false
	for tween in self.tweens:
		tween.kill()
	self.tweens.clear()

	var snapshot = dungeon_model.snapshot_creature(0)
	$Creature.position.x = snapshot.position.x
	$Creature.position.y = snapshot.position.y
