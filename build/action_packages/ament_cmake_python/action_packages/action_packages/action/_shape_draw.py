# generated from rosidl_generator_py/resource/_idl.py.em
# with input from action_packages:action/ShapeDraw.idl
# generated code does not contain a copyright notice


# Import statements for member types

import builtins  # noqa: E402, I100

import rosidl_parser.definition  # noqa: E402, I100


class Metaclass_ShapeDraw_Goal(type):
    """Metaclass of message 'ShapeDraw_Goal'."""

    _CREATE_ROS_MESSAGE = None
    _CONVERT_FROM_PY = None
    _CONVERT_TO_PY = None
    _DESTROY_ROS_MESSAGE = None
    _TYPE_SUPPORT = None

    __constants = {
    }

    @classmethod
    def __import_type_support__(cls):
        try:
            from rosidl_generator_py import import_type_support
            module = import_type_support('action_packages')
        except ImportError:
            import logging
            import traceback
            logger = logging.getLogger(
                'action_packages.action.ShapeDraw_Goal')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__action__shape_draw__goal
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__action__shape_draw__goal
            cls._CONVERT_TO_PY = module.convert_to_py_msg__action__shape_draw__goal
            cls._TYPE_SUPPORT = module.type_support_msg__action__shape_draw__goal
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__action__shape_draw__goal

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class ShapeDraw_Goal(metaclass=Metaclass_ShapeDraw_Goal):
    """Message class 'ShapeDraw_Goal'."""

    __slots__ = [
        '_shape_name',
        '_side_size',
    ]

    _fields_and_field_types = {
        'shape_name': 'string',
        'side_size': 'int64',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.UnboundedString(),  # noqa: E501
        rosidl_parser.definition.BasicType('int64'),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.shape_name = kwargs.get('shape_name', str())
        self.side_size = kwargs.get('side_size', int())

    def __repr__(self):
        typename = self.__class__.__module__.split('.')
        typename.pop()
        typename.append(self.__class__.__name__)
        args = []
        for s, t in zip(self.__slots__, self.SLOT_TYPES):
            field = getattr(self, s)
            fieldstr = repr(field)
            # We use Python array type for fields that can be directly stored
            # in them, and "normal" sequences for everything else.  If it is
            # a type that we store in an array, strip off the 'array' portion.
            if (
                isinstance(t, rosidl_parser.definition.AbstractSequence) and
                isinstance(t.value_type, rosidl_parser.definition.BasicType) and
                t.value_type.typename in ['float', 'double', 'int8', 'uint8', 'int16', 'uint16', 'int32', 'uint32', 'int64', 'uint64']
            ):
                if len(field) == 0:
                    fieldstr = '[]'
                else:
                    assert fieldstr.startswith('array(')
                    prefix = "array('X', "
                    suffix = ')'
                    fieldstr = fieldstr[len(prefix):-len(suffix)]
            args.append(s[1:] + '=' + fieldstr)
        return '%s(%s)' % ('.'.join(typename), ', '.join(args))

    def __eq__(self, other):
        if not isinstance(other, self.__class__):
            return False
        if self.shape_name != other.shape_name:
            return False
        if self.side_size != other.side_size:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def shape_name(self):
        """Message field 'shape_name'."""
        return self._shape_name

    @shape_name.setter
    def shape_name(self, value):
        if __debug__:
            assert \
                isinstance(value, str), \
                "The 'shape_name' field must be of type 'str'"
        self._shape_name = value

    @builtins.property
    def side_size(self):
        """Message field 'side_size'."""
        return self._side_size

    @side_size.setter
    def side_size(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'side_size' field must be of type 'int'"
            assert value >= -9223372036854775808 and value < 9223372036854775808, \
                "The 'side_size' field must be an integer in [-9223372036854775808, 9223372036854775807]"
        self._side_size = value


# Import statements for member types

# already imported above
# import builtins

# already imported above
# import rosidl_parser.definition


class Metaclass_ShapeDraw_Result(type):
    """Metaclass of message 'ShapeDraw_Result'."""

    _CREATE_ROS_MESSAGE = None
    _CONVERT_FROM_PY = None
    _CONVERT_TO_PY = None
    _DESTROY_ROS_MESSAGE = None
    _TYPE_SUPPORT = None

    __constants = {
    }

    @classmethod
    def __import_type_support__(cls):
        try:
            from rosidl_generator_py import import_type_support
            module = import_type_support('action_packages')
        except ImportError:
            import logging
            import traceback
            logger = logging.getLogger(
                'action_packages.action.ShapeDraw_Result')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__action__shape_draw__result
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__action__shape_draw__result
            cls._CONVERT_TO_PY = module.convert_to_py_msg__action__shape_draw__result
            cls._TYPE_SUPPORT = module.type_support_msg__action__shape_draw__result
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__action__shape_draw__result

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class ShapeDraw_Result(metaclass=Metaclass_ShapeDraw_Result):
    """Message class 'ShapeDraw_Result'."""

    __slots__ = [
        '_shape_name_complete',
    ]

    _fields_and_field_types = {
        'shape_name_complete': 'string',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.UnboundedString(),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.shape_name_complete = kwargs.get('shape_name_complete', str())

    def __repr__(self):
        typename = self.__class__.__module__.split('.')
        typename.pop()
        typename.append(self.__class__.__name__)
        args = []
        for s, t in zip(self.__slots__, self.SLOT_TYPES):
            field = getattr(self, s)
            fieldstr = repr(field)
            # We use Python array type for fields that can be directly stored
            # in them, and "normal" sequences for everything else.  If it is
            # a type that we store in an array, strip off the 'array' portion.
            if (
                isinstance(t, rosidl_parser.definition.AbstractSequence) and
                isinstance(t.value_type, rosidl_parser.definition.BasicType) and
                t.value_type.typename in ['float', 'double', 'int8', 'uint8', 'int16', 'uint16', 'int32', 'uint32', 'int64', 'uint64']
            ):
                if len(field) == 0:
                    fieldstr = '[]'
                else:
                    assert fieldstr.startswith('array(')
                    prefix = "array('X', "
                    suffix = ')'
                    fieldstr = fieldstr[len(prefix):-len(suffix)]
            args.append(s[1:] + '=' + fieldstr)
        return '%s(%s)' % ('.'.join(typename), ', '.join(args))

    def __eq__(self, other):
        if not isinstance(other, self.__class__):
            return False
        if self.shape_name_complete != other.shape_name_complete:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def shape_name_complete(self):
        """Message field 'shape_name_complete'."""
        return self._shape_name_complete

    @shape_name_complete.setter
    def shape_name_complete(self, value):
        if __debug__:
            assert \
                isinstance(value, str), \
                "The 'shape_name_complete' field must be of type 'str'"
        self._shape_name_complete = value


# Import statements for member types

# already imported above
# import builtins

# already imported above
# import rosidl_parser.definition


class Metaclass_ShapeDraw_Feedback(type):
    """Metaclass of message 'ShapeDraw_Feedback'."""

    _CREATE_ROS_MESSAGE = None
    _CONVERT_FROM_PY = None
    _CONVERT_TO_PY = None
    _DESTROY_ROS_MESSAGE = None
    _TYPE_SUPPORT = None

    __constants = {
    }

    @classmethod
    def __import_type_support__(cls):
        try:
            from rosidl_generator_py import import_type_support
            module = import_type_support('action_packages')
        except ImportError:
            import logging
            import traceback
            logger = logging.getLogger(
                'action_packages.action.ShapeDraw_Feedback')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__action__shape_draw__feedback
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__action__shape_draw__feedback
            cls._CONVERT_TO_PY = module.convert_to_py_msg__action__shape_draw__feedback
            cls._TYPE_SUPPORT = module.type_support_msg__action__shape_draw__feedback
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__action__shape_draw__feedback

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class ShapeDraw_Feedback(metaclass=Metaclass_ShapeDraw_Feedback):
    """Message class 'ShapeDraw_Feedback'."""

    __slots__ = [
        '_side_complete',
        '_percentage_complete',
    ]

    _fields_and_field_types = {
        'side_complete': 'int64',
        'percentage_complete': 'int64',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.BasicType('int64'),  # noqa: E501
        rosidl_parser.definition.BasicType('int64'),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.side_complete = kwargs.get('side_complete', int())
        self.percentage_complete = kwargs.get('percentage_complete', int())

    def __repr__(self):
        typename = self.__class__.__module__.split('.')
        typename.pop()
        typename.append(self.__class__.__name__)
        args = []
        for s, t in zip(self.__slots__, self.SLOT_TYPES):
            field = getattr(self, s)
            fieldstr = repr(field)
            # We use Python array type for fields that can be directly stored
            # in them, and "normal" sequences for everything else.  If it is
            # a type that we store in an array, strip off the 'array' portion.
            if (
                isinstance(t, rosidl_parser.definition.AbstractSequence) and
                isinstance(t.value_type, rosidl_parser.definition.BasicType) and
                t.value_type.typename in ['float', 'double', 'int8', 'uint8', 'int16', 'uint16', 'int32', 'uint32', 'int64', 'uint64']
            ):
                if len(field) == 0:
                    fieldstr = '[]'
                else:
                    assert fieldstr.startswith('array(')
                    prefix = "array('X', "
                    suffix = ')'
                    fieldstr = fieldstr[len(prefix):-len(suffix)]
            args.append(s[1:] + '=' + fieldstr)
        return '%s(%s)' % ('.'.join(typename), ', '.join(args))

    def __eq__(self, other):
        if not isinstance(other, self.__class__):
            return False
        if self.side_complete != other.side_complete:
            return False
        if self.percentage_complete != other.percentage_complete:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def side_complete(self):
        """Message field 'side_complete'."""
        return self._side_complete

    @side_complete.setter
    def side_complete(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'side_complete' field must be of type 'int'"
            assert value >= -9223372036854775808 and value < 9223372036854775808, \
                "The 'side_complete' field must be an integer in [-9223372036854775808, 9223372036854775807]"
        self._side_complete = value

    @builtins.property
    def percentage_complete(self):
        """Message field 'percentage_complete'."""
        return self._percentage_complete

    @percentage_complete.setter
    def percentage_complete(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'percentage_complete' field must be of type 'int'"
            assert value >= -9223372036854775808 and value < 9223372036854775808, \
                "The 'percentage_complete' field must be an integer in [-9223372036854775808, 9223372036854775807]"
        self._percentage_complete = value


# Import statements for member types

# already imported above
# import builtins

# already imported above
# import rosidl_parser.definition


class Metaclass_ShapeDraw_SendGoal_Request(type):
    """Metaclass of message 'ShapeDraw_SendGoal_Request'."""

    _CREATE_ROS_MESSAGE = None
    _CONVERT_FROM_PY = None
    _CONVERT_TO_PY = None
    _DESTROY_ROS_MESSAGE = None
    _TYPE_SUPPORT = None

    __constants = {
    }

    @classmethod
    def __import_type_support__(cls):
        try:
            from rosidl_generator_py import import_type_support
            module = import_type_support('action_packages')
        except ImportError:
            import logging
            import traceback
            logger = logging.getLogger(
                'action_packages.action.ShapeDraw_SendGoal_Request')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__action__shape_draw__send_goal__request
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__action__shape_draw__send_goal__request
            cls._CONVERT_TO_PY = module.convert_to_py_msg__action__shape_draw__send_goal__request
            cls._TYPE_SUPPORT = module.type_support_msg__action__shape_draw__send_goal__request
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__action__shape_draw__send_goal__request

            from action_packages.action import ShapeDraw
            if ShapeDraw.Goal.__class__._TYPE_SUPPORT is None:
                ShapeDraw.Goal.__class__.__import_type_support__()

            from unique_identifier_msgs.msg import UUID
            if UUID.__class__._TYPE_SUPPORT is None:
                UUID.__class__.__import_type_support__()

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class ShapeDraw_SendGoal_Request(metaclass=Metaclass_ShapeDraw_SendGoal_Request):
    """Message class 'ShapeDraw_SendGoal_Request'."""

    __slots__ = [
        '_goal_id',
        '_goal',
    ]

    _fields_and_field_types = {
        'goal_id': 'unique_identifier_msgs/UUID',
        'goal': 'action_packages/ShapeDraw_Goal',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.NamespacedType(['unique_identifier_msgs', 'msg'], 'UUID'),  # noqa: E501
        rosidl_parser.definition.NamespacedType(['action_packages', 'action'], 'ShapeDraw_Goal'),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        from unique_identifier_msgs.msg import UUID
        self.goal_id = kwargs.get('goal_id', UUID())
        from action_packages.action._shape_draw import ShapeDraw_Goal
        self.goal = kwargs.get('goal', ShapeDraw_Goal())

    def __repr__(self):
        typename = self.__class__.__module__.split('.')
        typename.pop()
        typename.append(self.__class__.__name__)
        args = []
        for s, t in zip(self.__slots__, self.SLOT_TYPES):
            field = getattr(self, s)
            fieldstr = repr(field)
            # We use Python array type for fields that can be directly stored
            # in them, and "normal" sequences for everything else.  If it is
            # a type that we store in an array, strip off the 'array' portion.
            if (
                isinstance(t, rosidl_parser.definition.AbstractSequence) and
                isinstance(t.value_type, rosidl_parser.definition.BasicType) and
                t.value_type.typename in ['float', 'double', 'int8', 'uint8', 'int16', 'uint16', 'int32', 'uint32', 'int64', 'uint64']
            ):
                if len(field) == 0:
                    fieldstr = '[]'
                else:
                    assert fieldstr.startswith('array(')
                    prefix = "array('X', "
                    suffix = ')'
                    fieldstr = fieldstr[len(prefix):-len(suffix)]
            args.append(s[1:] + '=' + fieldstr)
        return '%s(%s)' % ('.'.join(typename), ', '.join(args))

    def __eq__(self, other):
        if not isinstance(other, self.__class__):
            return False
        if self.goal_id != other.goal_id:
            return False
        if self.goal != other.goal:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def goal_id(self):
        """Message field 'goal_id'."""
        return self._goal_id

    @goal_id.setter
    def goal_id(self, value):
        if __debug__:
            from unique_identifier_msgs.msg import UUID
            assert \
                isinstance(value, UUID), \
                "The 'goal_id' field must be a sub message of type 'UUID'"
        self._goal_id = value

    @builtins.property
    def goal(self):
        """Message field 'goal'."""
        return self._goal

    @goal.setter
    def goal(self, value):
        if __debug__:
            from action_packages.action._shape_draw import ShapeDraw_Goal
            assert \
                isinstance(value, ShapeDraw_Goal), \
                "The 'goal' field must be a sub message of type 'ShapeDraw_Goal'"
        self._goal = value


# Import statements for member types

# already imported above
# import builtins

# already imported above
# import rosidl_parser.definition


class Metaclass_ShapeDraw_SendGoal_Response(type):
    """Metaclass of message 'ShapeDraw_SendGoal_Response'."""

    _CREATE_ROS_MESSAGE = None
    _CONVERT_FROM_PY = None
    _CONVERT_TO_PY = None
    _DESTROY_ROS_MESSAGE = None
    _TYPE_SUPPORT = None

    __constants = {
    }

    @classmethod
    def __import_type_support__(cls):
        try:
            from rosidl_generator_py import import_type_support
            module = import_type_support('action_packages')
        except ImportError:
            import logging
            import traceback
            logger = logging.getLogger(
                'action_packages.action.ShapeDraw_SendGoal_Response')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__action__shape_draw__send_goal__response
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__action__shape_draw__send_goal__response
            cls._CONVERT_TO_PY = module.convert_to_py_msg__action__shape_draw__send_goal__response
            cls._TYPE_SUPPORT = module.type_support_msg__action__shape_draw__send_goal__response
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__action__shape_draw__send_goal__response

            from builtin_interfaces.msg import Time
            if Time.__class__._TYPE_SUPPORT is None:
                Time.__class__.__import_type_support__()

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class ShapeDraw_SendGoal_Response(metaclass=Metaclass_ShapeDraw_SendGoal_Response):
    """Message class 'ShapeDraw_SendGoal_Response'."""

    __slots__ = [
        '_accepted',
        '_stamp',
    ]

    _fields_and_field_types = {
        'accepted': 'boolean',
        'stamp': 'builtin_interfaces/Time',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.BasicType('boolean'),  # noqa: E501
        rosidl_parser.definition.NamespacedType(['builtin_interfaces', 'msg'], 'Time'),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.accepted = kwargs.get('accepted', bool())
        from builtin_interfaces.msg import Time
        self.stamp = kwargs.get('stamp', Time())

    def __repr__(self):
        typename = self.__class__.__module__.split('.')
        typename.pop()
        typename.append(self.__class__.__name__)
        args = []
        for s, t in zip(self.__slots__, self.SLOT_TYPES):
            field = getattr(self, s)
            fieldstr = repr(field)
            # We use Python array type for fields that can be directly stored
            # in them, and "normal" sequences for everything else.  If it is
            # a type that we store in an array, strip off the 'array' portion.
            if (
                isinstance(t, rosidl_parser.definition.AbstractSequence) and
                isinstance(t.value_type, rosidl_parser.definition.BasicType) and
                t.value_type.typename in ['float', 'double', 'int8', 'uint8', 'int16', 'uint16', 'int32', 'uint32', 'int64', 'uint64']
            ):
                if len(field) == 0:
                    fieldstr = '[]'
                else:
                    assert fieldstr.startswith('array(')
                    prefix = "array('X', "
                    suffix = ')'
                    fieldstr = fieldstr[len(prefix):-len(suffix)]
            args.append(s[1:] + '=' + fieldstr)
        return '%s(%s)' % ('.'.join(typename), ', '.join(args))

    def __eq__(self, other):
        if not isinstance(other, self.__class__):
            return False
        if self.accepted != other.accepted:
            return False
        if self.stamp != other.stamp:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def accepted(self):
        """Message field 'accepted'."""
        return self._accepted

    @accepted.setter
    def accepted(self, value):
        if __debug__:
            assert \
                isinstance(value, bool), \
                "The 'accepted' field must be of type 'bool'"
        self._accepted = value

    @builtins.property
    def stamp(self):
        """Message field 'stamp'."""
        return self._stamp

    @stamp.setter
    def stamp(self, value):
        if __debug__:
            from builtin_interfaces.msg import Time
            assert \
                isinstance(value, Time), \
                "The 'stamp' field must be a sub message of type 'Time'"
        self._stamp = value


class Metaclass_ShapeDraw_SendGoal(type):
    """Metaclass of service 'ShapeDraw_SendGoal'."""

    _TYPE_SUPPORT = None

    @classmethod
    def __import_type_support__(cls):
        try:
            from rosidl_generator_py import import_type_support
            module = import_type_support('action_packages')
        except ImportError:
            import logging
            import traceback
            logger = logging.getLogger(
                'action_packages.action.ShapeDraw_SendGoal')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._TYPE_SUPPORT = module.type_support_srv__action__shape_draw__send_goal

            from action_packages.action import _shape_draw
            if _shape_draw.Metaclass_ShapeDraw_SendGoal_Request._TYPE_SUPPORT is None:
                _shape_draw.Metaclass_ShapeDraw_SendGoal_Request.__import_type_support__()
            if _shape_draw.Metaclass_ShapeDraw_SendGoal_Response._TYPE_SUPPORT is None:
                _shape_draw.Metaclass_ShapeDraw_SendGoal_Response.__import_type_support__()


class ShapeDraw_SendGoal(metaclass=Metaclass_ShapeDraw_SendGoal):
    from action_packages.action._shape_draw import ShapeDraw_SendGoal_Request as Request
    from action_packages.action._shape_draw import ShapeDraw_SendGoal_Response as Response

    def __init__(self):
        raise NotImplementedError('Service classes can not be instantiated')


# Import statements for member types

# already imported above
# import builtins

# already imported above
# import rosidl_parser.definition


class Metaclass_ShapeDraw_GetResult_Request(type):
    """Metaclass of message 'ShapeDraw_GetResult_Request'."""

    _CREATE_ROS_MESSAGE = None
    _CONVERT_FROM_PY = None
    _CONVERT_TO_PY = None
    _DESTROY_ROS_MESSAGE = None
    _TYPE_SUPPORT = None

    __constants = {
    }

    @classmethod
    def __import_type_support__(cls):
        try:
            from rosidl_generator_py import import_type_support
            module = import_type_support('action_packages')
        except ImportError:
            import logging
            import traceback
            logger = logging.getLogger(
                'action_packages.action.ShapeDraw_GetResult_Request')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__action__shape_draw__get_result__request
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__action__shape_draw__get_result__request
            cls._CONVERT_TO_PY = module.convert_to_py_msg__action__shape_draw__get_result__request
            cls._TYPE_SUPPORT = module.type_support_msg__action__shape_draw__get_result__request
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__action__shape_draw__get_result__request

            from unique_identifier_msgs.msg import UUID
            if UUID.__class__._TYPE_SUPPORT is None:
                UUID.__class__.__import_type_support__()

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class ShapeDraw_GetResult_Request(metaclass=Metaclass_ShapeDraw_GetResult_Request):
    """Message class 'ShapeDraw_GetResult_Request'."""

    __slots__ = [
        '_goal_id',
    ]

    _fields_and_field_types = {
        'goal_id': 'unique_identifier_msgs/UUID',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.NamespacedType(['unique_identifier_msgs', 'msg'], 'UUID'),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        from unique_identifier_msgs.msg import UUID
        self.goal_id = kwargs.get('goal_id', UUID())

    def __repr__(self):
        typename = self.__class__.__module__.split('.')
        typename.pop()
        typename.append(self.__class__.__name__)
        args = []
        for s, t in zip(self.__slots__, self.SLOT_TYPES):
            field = getattr(self, s)
            fieldstr = repr(field)
            # We use Python array type for fields that can be directly stored
            # in them, and "normal" sequences for everything else.  If it is
            # a type that we store in an array, strip off the 'array' portion.
            if (
                isinstance(t, rosidl_parser.definition.AbstractSequence) and
                isinstance(t.value_type, rosidl_parser.definition.BasicType) and
                t.value_type.typename in ['float', 'double', 'int8', 'uint8', 'int16', 'uint16', 'int32', 'uint32', 'int64', 'uint64']
            ):
                if len(field) == 0:
                    fieldstr = '[]'
                else:
                    assert fieldstr.startswith('array(')
                    prefix = "array('X', "
                    suffix = ')'
                    fieldstr = fieldstr[len(prefix):-len(suffix)]
            args.append(s[1:] + '=' + fieldstr)
        return '%s(%s)' % ('.'.join(typename), ', '.join(args))

    def __eq__(self, other):
        if not isinstance(other, self.__class__):
            return False
        if self.goal_id != other.goal_id:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def goal_id(self):
        """Message field 'goal_id'."""
        return self._goal_id

    @goal_id.setter
    def goal_id(self, value):
        if __debug__:
            from unique_identifier_msgs.msg import UUID
            assert \
                isinstance(value, UUID), \
                "The 'goal_id' field must be a sub message of type 'UUID'"
        self._goal_id = value


# Import statements for member types

# already imported above
# import builtins

# already imported above
# import rosidl_parser.definition


class Metaclass_ShapeDraw_GetResult_Response(type):
    """Metaclass of message 'ShapeDraw_GetResult_Response'."""

    _CREATE_ROS_MESSAGE = None
    _CONVERT_FROM_PY = None
    _CONVERT_TO_PY = None
    _DESTROY_ROS_MESSAGE = None
    _TYPE_SUPPORT = None

    __constants = {
    }

    @classmethod
    def __import_type_support__(cls):
        try:
            from rosidl_generator_py import import_type_support
            module = import_type_support('action_packages')
        except ImportError:
            import logging
            import traceback
            logger = logging.getLogger(
                'action_packages.action.ShapeDraw_GetResult_Response')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__action__shape_draw__get_result__response
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__action__shape_draw__get_result__response
            cls._CONVERT_TO_PY = module.convert_to_py_msg__action__shape_draw__get_result__response
            cls._TYPE_SUPPORT = module.type_support_msg__action__shape_draw__get_result__response
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__action__shape_draw__get_result__response

            from action_packages.action import ShapeDraw
            if ShapeDraw.Result.__class__._TYPE_SUPPORT is None:
                ShapeDraw.Result.__class__.__import_type_support__()

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class ShapeDraw_GetResult_Response(metaclass=Metaclass_ShapeDraw_GetResult_Response):
    """Message class 'ShapeDraw_GetResult_Response'."""

    __slots__ = [
        '_status',
        '_result',
    ]

    _fields_and_field_types = {
        'status': 'int8',
        'result': 'action_packages/ShapeDraw_Result',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.BasicType('int8'),  # noqa: E501
        rosidl_parser.definition.NamespacedType(['action_packages', 'action'], 'ShapeDraw_Result'),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.status = kwargs.get('status', int())
        from action_packages.action._shape_draw import ShapeDraw_Result
        self.result = kwargs.get('result', ShapeDraw_Result())

    def __repr__(self):
        typename = self.__class__.__module__.split('.')
        typename.pop()
        typename.append(self.__class__.__name__)
        args = []
        for s, t in zip(self.__slots__, self.SLOT_TYPES):
            field = getattr(self, s)
            fieldstr = repr(field)
            # We use Python array type for fields that can be directly stored
            # in them, and "normal" sequences for everything else.  If it is
            # a type that we store in an array, strip off the 'array' portion.
            if (
                isinstance(t, rosidl_parser.definition.AbstractSequence) and
                isinstance(t.value_type, rosidl_parser.definition.BasicType) and
                t.value_type.typename in ['float', 'double', 'int8', 'uint8', 'int16', 'uint16', 'int32', 'uint32', 'int64', 'uint64']
            ):
                if len(field) == 0:
                    fieldstr = '[]'
                else:
                    assert fieldstr.startswith('array(')
                    prefix = "array('X', "
                    suffix = ')'
                    fieldstr = fieldstr[len(prefix):-len(suffix)]
            args.append(s[1:] + '=' + fieldstr)
        return '%s(%s)' % ('.'.join(typename), ', '.join(args))

    def __eq__(self, other):
        if not isinstance(other, self.__class__):
            return False
        if self.status != other.status:
            return False
        if self.result != other.result:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def status(self):
        """Message field 'status'."""
        return self._status

    @status.setter
    def status(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'status' field must be of type 'int'"
            assert value >= -128 and value < 128, \
                "The 'status' field must be an integer in [-128, 127]"
        self._status = value

    @builtins.property
    def result(self):
        """Message field 'result'."""
        return self._result

    @result.setter
    def result(self, value):
        if __debug__:
            from action_packages.action._shape_draw import ShapeDraw_Result
            assert \
                isinstance(value, ShapeDraw_Result), \
                "The 'result' field must be a sub message of type 'ShapeDraw_Result'"
        self._result = value


class Metaclass_ShapeDraw_GetResult(type):
    """Metaclass of service 'ShapeDraw_GetResult'."""

    _TYPE_SUPPORT = None

    @classmethod
    def __import_type_support__(cls):
        try:
            from rosidl_generator_py import import_type_support
            module = import_type_support('action_packages')
        except ImportError:
            import logging
            import traceback
            logger = logging.getLogger(
                'action_packages.action.ShapeDraw_GetResult')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._TYPE_SUPPORT = module.type_support_srv__action__shape_draw__get_result

            from action_packages.action import _shape_draw
            if _shape_draw.Metaclass_ShapeDraw_GetResult_Request._TYPE_SUPPORT is None:
                _shape_draw.Metaclass_ShapeDraw_GetResult_Request.__import_type_support__()
            if _shape_draw.Metaclass_ShapeDraw_GetResult_Response._TYPE_SUPPORT is None:
                _shape_draw.Metaclass_ShapeDraw_GetResult_Response.__import_type_support__()


class ShapeDraw_GetResult(metaclass=Metaclass_ShapeDraw_GetResult):
    from action_packages.action._shape_draw import ShapeDraw_GetResult_Request as Request
    from action_packages.action._shape_draw import ShapeDraw_GetResult_Response as Response

    def __init__(self):
        raise NotImplementedError('Service classes can not be instantiated')


# Import statements for member types

# already imported above
# import builtins

# already imported above
# import rosidl_parser.definition


class Metaclass_ShapeDraw_FeedbackMessage(type):
    """Metaclass of message 'ShapeDraw_FeedbackMessage'."""

    _CREATE_ROS_MESSAGE = None
    _CONVERT_FROM_PY = None
    _CONVERT_TO_PY = None
    _DESTROY_ROS_MESSAGE = None
    _TYPE_SUPPORT = None

    __constants = {
    }

    @classmethod
    def __import_type_support__(cls):
        try:
            from rosidl_generator_py import import_type_support
            module = import_type_support('action_packages')
        except ImportError:
            import logging
            import traceback
            logger = logging.getLogger(
                'action_packages.action.ShapeDraw_FeedbackMessage')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__action__shape_draw__feedback_message
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__action__shape_draw__feedback_message
            cls._CONVERT_TO_PY = module.convert_to_py_msg__action__shape_draw__feedback_message
            cls._TYPE_SUPPORT = module.type_support_msg__action__shape_draw__feedback_message
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__action__shape_draw__feedback_message

            from action_packages.action import ShapeDraw
            if ShapeDraw.Feedback.__class__._TYPE_SUPPORT is None:
                ShapeDraw.Feedback.__class__.__import_type_support__()

            from unique_identifier_msgs.msg import UUID
            if UUID.__class__._TYPE_SUPPORT is None:
                UUID.__class__.__import_type_support__()

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class ShapeDraw_FeedbackMessage(metaclass=Metaclass_ShapeDraw_FeedbackMessage):
    """Message class 'ShapeDraw_FeedbackMessage'."""

    __slots__ = [
        '_goal_id',
        '_feedback',
    ]

    _fields_and_field_types = {
        'goal_id': 'unique_identifier_msgs/UUID',
        'feedback': 'action_packages/ShapeDraw_Feedback',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.NamespacedType(['unique_identifier_msgs', 'msg'], 'UUID'),  # noqa: E501
        rosidl_parser.definition.NamespacedType(['action_packages', 'action'], 'ShapeDraw_Feedback'),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        from unique_identifier_msgs.msg import UUID
        self.goal_id = kwargs.get('goal_id', UUID())
        from action_packages.action._shape_draw import ShapeDraw_Feedback
        self.feedback = kwargs.get('feedback', ShapeDraw_Feedback())

    def __repr__(self):
        typename = self.__class__.__module__.split('.')
        typename.pop()
        typename.append(self.__class__.__name__)
        args = []
        for s, t in zip(self.__slots__, self.SLOT_TYPES):
            field = getattr(self, s)
            fieldstr = repr(field)
            # We use Python array type for fields that can be directly stored
            # in them, and "normal" sequences for everything else.  If it is
            # a type that we store in an array, strip off the 'array' portion.
            if (
                isinstance(t, rosidl_parser.definition.AbstractSequence) and
                isinstance(t.value_type, rosidl_parser.definition.BasicType) and
                t.value_type.typename in ['float', 'double', 'int8', 'uint8', 'int16', 'uint16', 'int32', 'uint32', 'int64', 'uint64']
            ):
                if len(field) == 0:
                    fieldstr = '[]'
                else:
                    assert fieldstr.startswith('array(')
                    prefix = "array('X', "
                    suffix = ')'
                    fieldstr = fieldstr[len(prefix):-len(suffix)]
            args.append(s[1:] + '=' + fieldstr)
        return '%s(%s)' % ('.'.join(typename), ', '.join(args))

    def __eq__(self, other):
        if not isinstance(other, self.__class__):
            return False
        if self.goal_id != other.goal_id:
            return False
        if self.feedback != other.feedback:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def goal_id(self):
        """Message field 'goal_id'."""
        return self._goal_id

    @goal_id.setter
    def goal_id(self, value):
        if __debug__:
            from unique_identifier_msgs.msg import UUID
            assert \
                isinstance(value, UUID), \
                "The 'goal_id' field must be a sub message of type 'UUID'"
        self._goal_id = value

    @builtins.property
    def feedback(self):
        """Message field 'feedback'."""
        return self._feedback

    @feedback.setter
    def feedback(self, value):
        if __debug__:
            from action_packages.action._shape_draw import ShapeDraw_Feedback
            assert \
                isinstance(value, ShapeDraw_Feedback), \
                "The 'feedback' field must be a sub message of type 'ShapeDraw_Feedback'"
        self._feedback = value


class Metaclass_ShapeDraw(type):
    """Metaclass of action 'ShapeDraw'."""

    _TYPE_SUPPORT = None

    @classmethod
    def __import_type_support__(cls):
        try:
            from rosidl_generator_py import import_type_support
            module = import_type_support('action_packages')
        except ImportError:
            import logging
            import traceback
            logger = logging.getLogger(
                'action_packages.action.ShapeDraw')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._TYPE_SUPPORT = module.type_support_action__action__shape_draw

            from action_msgs.msg import _goal_status_array
            if _goal_status_array.Metaclass_GoalStatusArray._TYPE_SUPPORT is None:
                _goal_status_array.Metaclass_GoalStatusArray.__import_type_support__()
            from action_msgs.srv import _cancel_goal
            if _cancel_goal.Metaclass_CancelGoal._TYPE_SUPPORT is None:
                _cancel_goal.Metaclass_CancelGoal.__import_type_support__()

            from action_packages.action import _shape_draw
            if _shape_draw.Metaclass_ShapeDraw_SendGoal._TYPE_SUPPORT is None:
                _shape_draw.Metaclass_ShapeDraw_SendGoal.__import_type_support__()
            if _shape_draw.Metaclass_ShapeDraw_GetResult._TYPE_SUPPORT is None:
                _shape_draw.Metaclass_ShapeDraw_GetResult.__import_type_support__()
            if _shape_draw.Metaclass_ShapeDraw_FeedbackMessage._TYPE_SUPPORT is None:
                _shape_draw.Metaclass_ShapeDraw_FeedbackMessage.__import_type_support__()


class ShapeDraw(metaclass=Metaclass_ShapeDraw):

    # The goal message defined in the action definition.
    from action_packages.action._shape_draw import ShapeDraw_Goal as Goal
    # The result message defined in the action definition.
    from action_packages.action._shape_draw import ShapeDraw_Result as Result
    # The feedback message defined in the action definition.
    from action_packages.action._shape_draw import ShapeDraw_Feedback as Feedback

    class Impl:

        # The send_goal service using a wrapped version of the goal message as a request.
        from action_packages.action._shape_draw import ShapeDraw_SendGoal as SendGoalService
        # The get_result service using a wrapped version of the result message as a response.
        from action_packages.action._shape_draw import ShapeDraw_GetResult as GetResultService
        # The feedback message with generic fields which wraps the feedback message.
        from action_packages.action._shape_draw import ShapeDraw_FeedbackMessage as FeedbackMessage

        # The generic service to cancel a goal.
        from action_msgs.srv._cancel_goal import CancelGoal as CancelGoalService
        # The generic message for get the status of a goal.
        from action_msgs.msg._goal_status_array import GoalStatusArray as GoalStatusMessage

    def __init__(self):
        raise NotImplementedError('Action classes can not be instantiated')
