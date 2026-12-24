import rclpy
from rclpy.node import Node
from action_packages.srv import TwoIntSrv
from action_packages.msg import TwoInt

class GetStatsService(Node):
    def __init__(self):
        super().__init__('getstats_service')
        self.dist = 0
        self.shapes = 0
        self.srv = self.create_service(
            TwoIntSrv,
            'getstats',
            self.callback,
        )

        self.subs = self.create_subscription(
            TwoInt,
            'latest_stats',
            self.sub_callback,
            10
        )

    def sub_callback(self, msg):
        self.shapes = msg.shapes
        self.dist = msg.dist
    

    def callback(self, request, response):
        response.dist = self.dist
        response.shapes = self.shapes
        self.get_logger().info('Service responded :D')
        return response

def main(args=None):
    rclpy.init(args=args)
    node = GetStatsService()
    try:
        rclpy.spin(node)
    except KeyboardInterrupt:
        pass
    finally:
        node.destroy_node()
        rclpy.shutdown()


if __name__ == '__main__':
    main()
