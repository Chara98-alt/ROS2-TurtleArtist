# Turtle Artist Task

## Prerequisites
- Ubuntu 22.04 with ROS2 Humble installed and souced
- 'turtlesim', 'tf2_ros', and 'rosdep'

## Installation and Build
- Navigate to the workspace and resolve dependencies
```bash
rosdep update
rosdep install --from-paths src --ignore-src --rosdistro humble -r
```
- Build the workspace
```bash
colcon build
```
- Source the workspace
```bash
source install/setup.bash
```

## Launch Instructions
- Starts all the nodes (Turtlesim, Shape_Server, getstats_service, stats and turtle_follower)
```
ros2 launch art_turtle artist.launch.py
```

## Action Usage
```
ros2 action send_goal /shape_draw action_packages/action/ShapeDraw "{shape_name: 'triangle', side_size: 2}" --feedback
```
- shape_name: string (either 'triangle' or 'square')
- side_size: int

## Update parameters at runtime
```
ros2 param set /shape_server linear_speed 2.5
ros2 param set /shape_server pen_color "[0, 255, 0]"
```
