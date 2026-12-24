// generated from rosidl_typesupport_fastrtps_cpp/resource/idl__type_support.cpp.em
// with input from action_packages:msg/TwoInt.idl
// generated code does not contain a copyright notice
#include "action_packages/msg/detail/two_int__rosidl_typesupport_fastrtps_cpp.hpp"
#include "action_packages/msg/detail/two_int__struct.hpp"

#include <limits>
#include <stdexcept>
#include <string>
#include "rosidl_typesupport_cpp/message_type_support.hpp"
#include "rosidl_typesupport_fastrtps_cpp/identifier.hpp"
#include "rosidl_typesupport_fastrtps_cpp/message_type_support.h"
#include "rosidl_typesupport_fastrtps_cpp/message_type_support_decl.hpp"
#include "rosidl_typesupport_fastrtps_cpp/wstring_conversion.hpp"
#include "fastcdr/Cdr.h"


// forward declaration of message dependencies and their conversion functions

namespace action_packages
{

namespace msg
{

namespace typesupport_fastrtps_cpp
{

bool
ROSIDL_TYPESUPPORT_FASTRTPS_CPP_PUBLIC_action_packages
cdr_serialize(
  const action_packages::msg::TwoInt & ros_message,
  eprosima::fastcdr::Cdr & cdr)
{
  // Member: dist
  cdr << ros_message.dist;
  // Member: shapes
  cdr << ros_message.shapes;
  return true;
}

bool
ROSIDL_TYPESUPPORT_FASTRTPS_CPP_PUBLIC_action_packages
cdr_deserialize(
  eprosima::fastcdr::Cdr & cdr,
  action_packages::msg::TwoInt & ros_message)
{
  // Member: dist
  cdr >> ros_message.dist;

  // Member: shapes
  cdr >> ros_message.shapes;

  return true;
}  // NOLINT(readability/fn_size)

size_t
ROSIDL_TYPESUPPORT_FASTRTPS_CPP_PUBLIC_action_packages
get_serialized_size(
  const action_packages::msg::TwoInt & ros_message,
  size_t current_alignment)
{
  size_t initial_alignment = current_alignment;

  const size_t padding = 4;
  const size_t wchar_size = 4;
  (void)padding;
  (void)wchar_size;

  // Member: dist
  {
    size_t item_size = sizeof(ros_message.dist);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // Member: shapes
  {
    size_t item_size = sizeof(ros_message.shapes);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }

  return current_alignment - initial_alignment;
}

size_t
ROSIDL_TYPESUPPORT_FASTRTPS_CPP_PUBLIC_action_packages
max_serialized_size_TwoInt(
  bool & full_bounded,
  bool & is_plain,
  size_t current_alignment)
{
  size_t initial_alignment = current_alignment;

  const size_t padding = 4;
  const size_t wchar_size = 4;
  size_t last_member_size = 0;
  (void)last_member_size;
  (void)padding;
  (void)wchar_size;

  full_bounded = true;
  is_plain = true;


  // Member: dist
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint16_t);
    current_alignment += array_size * sizeof(uint16_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint16_t));
  }

  // Member: shapes
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint16_t);
    current_alignment += array_size * sizeof(uint16_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint16_t));
  }

  size_t ret_val = current_alignment - initial_alignment;
  if (is_plain) {
    // All members are plain, and type is not empty.
    // We still need to check that the in-memory alignment
    // is the same as the CDR mandated alignment.
    using DataType = action_packages::msg::TwoInt;
    is_plain =
      (
      offsetof(DataType, shapes) +
      last_member_size
      ) == ret_val;
  }

  return ret_val;
}

static bool _TwoInt__cdr_serialize(
  const void * untyped_ros_message,
  eprosima::fastcdr::Cdr & cdr)
{
  auto typed_message =
    static_cast<const action_packages::msg::TwoInt *>(
    untyped_ros_message);
  return cdr_serialize(*typed_message, cdr);
}

static bool _TwoInt__cdr_deserialize(
  eprosima::fastcdr::Cdr & cdr,
  void * untyped_ros_message)
{
  auto typed_message =
    static_cast<action_packages::msg::TwoInt *>(
    untyped_ros_message);
  return cdr_deserialize(cdr, *typed_message);
}

static uint32_t _TwoInt__get_serialized_size(
  const void * untyped_ros_message)
{
  auto typed_message =
    static_cast<const action_packages::msg::TwoInt *>(
    untyped_ros_message);
  return static_cast<uint32_t>(get_serialized_size(*typed_message, 0));
}

static size_t _TwoInt__max_serialized_size(char & bounds_info)
{
  bool full_bounded;
  bool is_plain;
  size_t ret_val;

  ret_val = max_serialized_size_TwoInt(full_bounded, is_plain, 0);

  bounds_info =
    is_plain ? ROSIDL_TYPESUPPORT_FASTRTPS_PLAIN_TYPE :
    full_bounded ? ROSIDL_TYPESUPPORT_FASTRTPS_BOUNDED_TYPE : ROSIDL_TYPESUPPORT_FASTRTPS_UNBOUNDED_TYPE;
  return ret_val;
}

static message_type_support_callbacks_t _TwoInt__callbacks = {
  "action_packages::msg",
  "TwoInt",
  _TwoInt__cdr_serialize,
  _TwoInt__cdr_deserialize,
  _TwoInt__get_serialized_size,
  _TwoInt__max_serialized_size
};

static rosidl_message_type_support_t _TwoInt__handle = {
  rosidl_typesupport_fastrtps_cpp::typesupport_identifier,
  &_TwoInt__callbacks,
  get_message_typesupport_handle_function,
};

}  // namespace typesupport_fastrtps_cpp

}  // namespace msg

}  // namespace action_packages

namespace rosidl_typesupport_fastrtps_cpp
{

template<>
ROSIDL_TYPESUPPORT_FASTRTPS_CPP_EXPORT_action_packages
const rosidl_message_type_support_t *
get_message_type_support_handle<action_packages::msg::TwoInt>()
{
  return &action_packages::msg::typesupport_fastrtps_cpp::_TwoInt__handle;
}

}  // namespace rosidl_typesupport_fastrtps_cpp

#ifdef __cplusplus
extern "C"
{
#endif

const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_cpp, action_packages, msg, TwoInt)() {
  return &action_packages::msg::typesupport_fastrtps_cpp::_TwoInt__handle;
}

#ifdef __cplusplus
}
#endif
