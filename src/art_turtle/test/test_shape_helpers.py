from unittest.mock import patch
import pytest
import rclpy

from art_turtle.shape_server import ShapeServer

@pytest.fixture(scope='module')
def node():
    rclpy.init()
    server = ShapeServer()
    yield server
    server.destroy_node()
    rclpy.shutdown()

def test_straight_turtle(node):
    with patch.object(node.publisher_turtle1, 'publish') as mock_cmd, \
        patch.object(node.stats_publisher_dist, 'publish') as mock_dist, \
        patch('art_turtle.shape_server.time.sleep'):
        node.straight_turtle(3)

    mock_cmd.assert_called_once()
    twist_msg = mock_cmd.call_args[0][0]
    assert twist_msg.linear.x == 3.0
    assert twist_msg.angular.z == 0.0

    mock_dist.assert_called_once()
    dist_msg = mock_dist.call_args[0][0]
    assert dist_msg.data == 3