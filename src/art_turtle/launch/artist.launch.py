from launch import LaunchDescription
from ament_index_python.packages import get_package_share_directory
from launch_ros.actions import Node
from launch.actions import DeclareLaunchArgument
from launch.substitutions import LaunchConfiguration
import os


def generate_launch_description():
    config = os.path.join(
        get_package_share_directory('art_turtle'),
        'config',
        'params.yaml'
    )

    linear_speed = DeclareLaunchArgument(
        'linear_speed',
        default_value='1.0',
        description='Default linear speed for turtle1',
    )

    pen_arg = DeclareLaunchArgument(
        'pen_color',
        default_value='[255, 255, 255]',
        description='RGB'
    )

    return LaunchDescription([
        linear_speed,
        pen_arg,
        Node(
            package='turtlesim',
            executable='turtlesim_node',
            name='turtlesim',
        ),
        Node(
            package='art_turtle',
            executable='getstats_service',
            name='getstats_service',
            output='screen',
        ),
        Node(
            package='art_turtle',
            executable='shape_server',
            name='shape_server',
            parameters=[
                config,
                {
                    'linear_speed': LaunchConfiguration('linear_speed'),
                    'pen_color': LaunchConfiguration('pen_color')    
                },
            ],
            output='screen',
        ),
        Node(
            package='art_turtle',
            executable='stats',
            name='stats',
            output='screen',
        ),
        Node(
            package='art_turtle',
            executable='turtle_follower',
            name='turtle_follower',
            output='screen',
        ),
    ])
