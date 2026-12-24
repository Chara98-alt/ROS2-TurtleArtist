// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from action_packages:msg/TwoInt.idl
// generated code does not contain a copyright notice

#ifndef ACTION_PACKAGES__MSG__DETAIL__TWO_INT__STRUCT_H_
#define ACTION_PACKAGES__MSG__DETAIL__TWO_INT__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in msg/TwoInt in the package action_packages.
typedef struct action_packages__msg__TwoInt
{
  int16_t dist;
  int16_t shapes;
} action_packages__msg__TwoInt;

// Struct for a sequence of action_packages__msg__TwoInt.
typedef struct action_packages__msg__TwoInt__Sequence
{
  action_packages__msg__TwoInt * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} action_packages__msg__TwoInt__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // ACTION_PACKAGES__MSG__DETAIL__TWO_INT__STRUCT_H_
