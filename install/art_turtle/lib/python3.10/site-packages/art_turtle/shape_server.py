import time
import rclpy
from rclpy.node import Node
from rclpy.action import ActionServer, GoalResponse, CancelResponse, ActionClient
from action_packages.action import ShapeDraw
from turtlesim.action import RotateAbsolute
from geometry_msgs.msg import Twist, TransformStamped
from tf2_ros import TransformBroadcaster
import math
from turtlesim.msg import Pose
import numpy as np
from std_msgs.msg import Int16

# from docs
def quaternion_from_euler(ai, aj, ak):
    ai /= 2.0
    aj /= 2.0
    ak /= 2.0
    ci = math.cos(ai)
    si = math.sin(ai)
    cj = math.cos(aj)
    sj = math.sin(aj)
    ck = math.cos(ak)
    sk = math.sin(ak)
    cc = ci*ck
    cs = ci*sk
    sc = si*ck
    ss = si*sk

    q = np.empty((4, ))
    q[0] = cj*sc - sj*cs
    q[1] = cj*ss + sj*cc
    q[2] = cj*cs - sj*sc
    q[3] = cj*cc + sj*ss

    return q

class ShapeServer(Node):
    def __init__(self):
        super().__init__('shape_server')
        self._action_server = ActionServer(
            self,
            ShapeDraw,
            'shape_draw',
            execute_callback=self.execute_callback,
            cancel_callback=self.cancel_callback,
            goal_callback=self.goal_callback
        )

        self._rotation_client = ActionClient(
            self,
            RotateAbsolute,
            '/turtle1/rotate_absolute',
        )
        self.declare_parameter('linear_speed', 1.0)
        
        self.tf_broadcaster = TransformBroadcaster(self)
        self.pose_subs = self.create_subscription(Pose, '/turtle1/pose', self.handle_turtle_pose, 10)

        self.publisher_turtle1 = self.create_publisher(Twist, 'turtle1/cmd_vel', 10)
        self.stats_publisher_dist = self.create_publisher(Int16, 'stats_distance', 10)
        self.stats_publisher_no_of_shapes = self.create_publisher(Int16, 'stats_completed_shapes', 10)

    def handle_turtle_pose(self, msg):
        t = TransformStamped()

        t.header.stamp = self.get_clock().now().to_msg()
        t.header.frame_id = 'world'
        t.child_frame_id = 'turtle1'

        t.transform.translation.x = msg.x
        t.transform.translation.y = msg.y
        t.transform.translation.z = 0.0

        q = quaternion_from_euler(0, 0, msg.theta)
        t.transform.rotation.x = q[0]
        t.transform.rotation.y = q[1]
        t.transform.rotation.z = q[2]
        t.transform.rotation.w = q[3]

        self.tf_broadcaster.sendTransform(t)



    def cb_group(self):
        ...

    def cancel_callback(self, handle_idk):
        self.get_logger().info('Cancelled the goal')
        return CancelResponse.ACCEPT

    def goal_callback(self, goal_request_handle):
        shape_name = (goal_request_handle.shape_name).lower()
        if shape_name not in ['triangle', 'square']:
            self.get_logger().info(f'{shape_name} is invalid')
            return GoalResponse.REJECT
        
        return GoalResponse.ACCEPT

    def straight_turtle(self, size):
        msg = Twist()
        msg.linear.x = float(size)
        msg.angular.z = 0.0
        self.publisher_turtle1.publish(msg)
        time.sleep(1.0)
        
        msg = Int16()
        msg.data = int(size)
        self.stats_publisher_dist.publish(msg)

    def rotate_turtle(self, angle):
        goal = RotateAbsolute.Goal()
        goal.theta = float(angle)
        send_future = self._rotation_client.send_goal_async(goal, feedback_callback=None)
        rclpy.spin_until_future_complete(self, send_future)

        goal_handle = send_future.result()
        result_future = goal_handle.get_result_async()
        rclpy.spin_until_future_complete(self, result_future)

        result = result_future.result().result
        self.get_logger().info('Rotation complete')


    def draw_square(self, size, handle):
        side_angles = [math.pi/2, math.pi, -math.pi/2]
        count = 1
        self.straight_turtle(size)
        self.get_logger().info('Current_side: 1')
        for i in side_angles:
            feedback_msg = ShapeDraw.Feedback()
            feedback_msg.side_complete = count
            feedback_msg.percentage_complete = int((count) * (100/4))
            self.rotate_turtle(i)
            self.straight_turtle(size)
            handle.publish_feedback(feedback_msg)
            count += 1

        self.rotate_turtle(0)

        msg = Int16()
        msg.data = 1
        self.stats_publisher_no_of_shapes.publish(msg)
        

    def draw_triangle(self, size, handle):
        side_angles = [2 * math.pi / 3, -2 * math.pi / 3, 0.0]
        count = 1
        percent = 100
        for i in side_angles:
            feedback_msg = ShapeDraw.Feedback()
            feedback_msg.side_complete = count
            feedback_msg.percentage_complete = int((count) * (100/3))
            self.straight_turtle(size)
            self.rotate_turtle(i)
            handle.publish_feedback(feedback_msg)
            count += 1

        msg = Int16()
        msg.data = 1
        self.stats_publisher_no_of_shapes.publish(msg)
        
    
    def execute_callback(self, action_temp_handle):
        target_shape_name = action_temp_handle.request.shape_name
        if target_shape_name == 'triangle':
            self.draw_triangle(action_temp_handle.request.side_size, action_temp_handle)
        elif target_shape_name == 'square':
            self.draw_square(action_temp_handle.request.side_size, action_temp_handle)

        result = ShapeDraw.Result()
        if action_temp_handle.is_cancel_requested:
            action_temp_handle.canceled()
            result.shape_name_complete = "NONE"
            return result

        action_temp_handle.succeed()
        result.shape_name_complete = target_shape_name
        return result


def main(args=None):
    rclpy.init(args=args)
    node = ShapeServer()
    try:
        rclpy.spin(node)
    finally:
        node.destroy_node()
        rclpy.shutdown()

if __name__ == "__main__":
    main()