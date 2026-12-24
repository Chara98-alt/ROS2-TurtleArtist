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
## rqt Graph
<img width="4366" height="450" alt="rosgraph" src="https://github.com/user-attachments/assets/e9f79cb6-950e-4847-a9ea-1b5773d9b3f8" />

## tf2 Tree
<img width="959" height="460" alt="image" src="https://github.com/user-attachments/assets/3b74d8e4-2384-42cd-abb5-e4030a18e706" />

