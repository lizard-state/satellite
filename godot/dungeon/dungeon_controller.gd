extends Node3D


func _process(_delta: float) -> void:
	if Input.is_action_just_pressed("step_east"):
		$DungeonView.force_sync()
		$DungeonView.dungeon_model.test_step_right()

	if Input.is_action_just_pressed("step_west"):
		print($DungeonView.dungeon_model.get_creature_actions())
