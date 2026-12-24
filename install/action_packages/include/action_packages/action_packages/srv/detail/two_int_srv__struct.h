// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from action_packages:srv/TwoIntSrv.idl
// generated code does not contain a copyright notice

#ifndef ACTION_PACKAGES__SRV__DETAIL__TWO_INT_SRV__STRUCT_H_
#define ACTION_PACKAGES__SRV__DETAIL__TWO_INT_SRV__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in srv/TwoIntSrv in the package action_packages.
typedef struct action_packages__srv__TwoIntSrv_Request
{
  uint8_t structure_needs_at_least_one_member;
} action_packages__srv__TwoIntSrv_Request;

// Struct for a sequence of action_packages__srv__TwoIntSrv_Request.
typedef struct action_packages__srv__TwoIntSrv_Request__Sequence
{
  action_packages__srv__TwoIntSrv_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} action_packages__srv__TwoIntSrv_Request__Sequence;


// Constants defined in the message

/// Struct defined in srv/TwoIntSrv in the package action_packages.
typedef struct action_packages__srv__TwoIntSrv_Response
{
  int16_t dist;
  int16_t shapes;
} action_packages__srv__TwoIntSrv_Response;

// Struct for a sequence of action_packages__srv__TwoIntSrv_Response.
typedef struct action_packages__srv__TwoIntSrv_Response__Sequence
{
  action_packages__srv__TwoIntSrv_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} action_packages__srv__TwoIntSrv_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // ACTION_PACKAGES__SRV__DETAIL__TWO_INT_SRV__STRUCT_H_
