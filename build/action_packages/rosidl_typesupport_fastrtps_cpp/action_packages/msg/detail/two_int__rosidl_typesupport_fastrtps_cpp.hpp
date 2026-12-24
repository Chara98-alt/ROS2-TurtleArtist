// generated from rosidl_typesupport_fastrtps_cpp/resource/idl__rosidl_typesupport_fastrtps_cpp.hpp.em
// with input from action_packages:msg/TwoInt.idl
// generated code does not contain a copyright notice

#ifndef ACTION_PACKAGES__MSG__DETAIL__TWO_INT__ROSIDL_TYPESUPPORT_FASTRTPS_CPP_HPP_
#define ACTION_PACKAGES__MSG__DETAIL__TWO_INT__ROSIDL_TYPESUPPORT_FASTRTPS_CPP_HPP_

#include "rosidl_runtime_c/message_type_support_struct.h"
#include "rosidl_typesupport_interface/macros.h"
#include "action_packages/msg/rosidl_typesupport_fastrtps_cpp__visibility_control.h"
#include "action_packages/msg/detail/two_int__struct.hpp"

#ifndef _WIN32
# pragma GCC diagnostic push
# pragma GCC diagnostic ignored "-Wunused-parameter"
# ifdef __clang__
#  pragma clang diagnostic ignored "-Wdeprecated-register"
#  pragma clang diagnostic ignored "-Wreturn-type-c-linkage"
# endif
#endif
#ifndef _WIN32
# pragma GCC diagnostic pop
#endif

#include "fastcdr/Cdr.h"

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
  eprosima::fastcdr::Cdr & cdr);

bool
ROSIDL_TYPESUPPORT_FASTRTPS_CPP_PUBLIC_action_packages
cdr_deserialize(
  eprosima::fastcdr::Cdr & cdr,
  action_packages::msg::TwoInt & ros_message);

size_t
ROSIDL_TYPESUPPORT_FASTRTPS_CPP_PUBLIC_action_packages
get_serialized_size(
  const action_packages::msg::TwoInt & ros_message,
  size_t current_alignment);

size_t
ROSIDL_TYPESUPPORT_FASTRTPS_CPP_PUBLIC_action_packages
max_serialized_size_TwoInt(
  bool & full_bounded,
  bool & is_plain,
  size_t current_alignment);

}  // namespace typesupport_fastrtps_cpp

}  // namespace msg

}  // namespace action_packages

#ifdef __cplusplus
extern "C"
{
#endif

ROSIDL_TYPESUPPORT_FASTRTPS_CPP_PUBLIC_action_packages
const rosidl_message_type_support_t *
  ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_cpp, action_packages, msg, TwoInt)();

#ifdef __cplusplus
}
#endif

#endif  // ACTION_PACKAGES__MSG__DETAIL__TWO_INT__ROSIDL_TYPESUPPORT_FASTRTPS_CPP_HPP_
