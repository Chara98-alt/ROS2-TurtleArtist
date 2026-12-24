import rclpy
from rclpy.node import Node
from std_msgs.msg import Int16
from action_packages.msg import TwoInt

class StatsNode(Node):
    def __init__(self):
        super().__init__('stats_node')
        self.dist = 0
        self.shapes = 0

        self.stats_subscriber_dist = self.create_subscription(
            Int16,
            'stats_distance',
            self.dist_callback,
            10
        )

        self.stats_subscriber_shapes = self.create_subscription(
            Int16,
            'stats_completed_shapes',
            self.shapes_callback,
            10
        )

        self.pub = self.create_publisher(TwoInt, 'latest_stats', 10)

        self.stats_subscriber_dist
        self.stats_subscriber_shapes

    def dist_callback(self, msg):
        self.dist += msg.data
        self.send_data()

    def shapes_callback(self, msg):
        self.shapes += 1
        self.send_data()

    def send_data(self):
        msg_to_be_sent = TwoInt()
        msg_to_be_sent.dist = self.dist
        msg_to_be_sent.shapes = self.shapes
        self.pub.publish(msg_to_be_sent)

def main(args=None):
    rclpy.init(args=args)
    node = StatsNode()
    try:
        rclpy.spin(node)
    except KeyboardInterrupt:
        pass
    finally:
        node.destroy_node()
        rclpy.shutdown()


if __name__ == '__main__':
    main()
