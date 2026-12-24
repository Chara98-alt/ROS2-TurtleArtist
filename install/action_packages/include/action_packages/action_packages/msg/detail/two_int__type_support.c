// generated from rosidl_typesupport_introspection_c/resource/idl__type_support.c.em
// with input from action_packages:msg/TwoInt.idl
// generated code does not contain a copyright notice

#include <stddef.h>
#include "action_packages/msg/detail/two_int__rosidl_typesupport_introspection_c.h"
#include "action_packages/msg/rosidl_typesupport_introspection_c__visibility_control.h"
#include "rosidl_typesupport_introspection_c/field_types.h"
#include "rosidl_typesupport_introspection_c/identifier.h"
#include "rosidl_typesupport_introspection_c/message_introspection.h"
#include "action_packages/msg/detail/two_int__functions.h"
#include "action_packages/msg/detail/two_int__struct.h"


#ifdef __cplusplus
extern "C"
{
#endif

void action_packages__msg__TwoInt__rosidl_typesupport_introspection_c__TwoInt_init_function(
  void * message_memory, enum rosidl_runtime_c__message_initialization _init)
{
  // TODO(karsten1987): initializers are not yet implemented for typesupport c
  // see https://github.com/ros2/ros2/issues/397
  (void) _init;
  action_packages__msg__TwoInt__init(message_memory);
}

void action_packages__msg__TwoInt__rosidl_typesupport_introspection_c__TwoInt_fini_function(void * message_memory)
{
  action_packages__msg__TwoInt__fini(message_memory);
}

static rosidl_typesupport_introspection_c__MessageMember action_packages__msg__TwoInt__rosidl_typesupport_introspection_c__TwoInt_message_member_array[2] = {
  {
    "dist",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_INT16,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(action_packages__msg__TwoInt, dist),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "shapes",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_INT16,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(action_packages__msg__TwoInt, shapes),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  }
};

static const rosidl_typesupport_introspection_c__MessageMembers action_packages__msg__TwoInt__rosidl_typesupport_introspection_c__TwoInt_message_members = {
  "action_packages__msg",  // message namespace
  "TwoInt",  // message name
  2,  // number of fields
  sizeof(action_packages__msg__TwoInt),
  action_packages__msg__TwoInt__rosidl_typesupport_introspection_c__TwoInt_message_member_array,  // message members
  action_packages__msg__TwoInt__rosidl_typesupport_introspection_c__TwoInt_init_function,  // function to initialize message memory (memory has to be allocated)
  action_packages__msg__TwoInt__rosidl_typesupport_introspection_c__TwoInt_fini_function  // function to terminate message instance (will not free memory)
};

// this is not const since it must be initialized on first access
// since C does not allow non-integral compile-time constants
static rosidl_message_type_support_t action_packages__msg__TwoInt__rosidl_typesupport_introspection_c__TwoInt_message_type_support_handle = {
  0,
  &action_packages__msg__TwoInt__rosidl_typesupport_introspection_c__TwoInt_message_members,
  get_message_typesupport_handle_function,
};

ROSIDL_TYPESUPPORT_INTROSPECTION_C_EXPORT_action_packages
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, action_packages, msg, TwoInt)() {
  if (!action_packages__msg__TwoInt__rosidl_typesupport_introspection_c__TwoInt_message_type_support_handle.typesupport_identifier) {
    action_packages__msg__TwoInt__rosidl_typesupport_introspection_c__TwoInt_message_type_support_handle.typesupport_identifier =
      rosidl_typesupport_introspection_c__identifier;
  }
  return &action_packages__msg__TwoInt__rosidl_typesupport_introspection_c__TwoInt_message_type_support_handle;
}
#ifdef __cplusplus
}
#endif
