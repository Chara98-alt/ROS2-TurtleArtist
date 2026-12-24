// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from action_packages:action/ShapeDraw.idl
// generated code does not contain a copyright notice

#ifndef ACTION_PACKAGES__ACTION__DETAIL__SHAPE_DRAW__STRUCT_H_
#define ACTION_PACKAGES__ACTION__DETAIL__SHAPE_DRAW__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'shape_name'
#include "rosidl_runtime_c/string.h"

/// Struct defined in action/ShapeDraw in the package action_packages.
typedef struct action_packages__action__ShapeDraw_Goal
{
  rosidl_runtime_c__String shape_name;
  int64_t side_size;
} action_packages__action__ShapeDraw_Goal;

// Struct for a sequence of action_packages__action__ShapeDraw_Goal.
typedef struct action_packages__action__ShapeDraw_Goal__Sequence
{
  action_packages__action__ShapeDraw_Goal * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} action_packages__action__ShapeDraw_Goal__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'shape_name_complete'
// already included above
// #include "rosidl_runtime_c/string.h"

/// Struct defined in action/ShapeDraw in the package action_packages.
typedef struct action_packages__action__ShapeDraw_Result
{
  rosidl_runtime_c__String shape_name_complete;
} action_packages__action__ShapeDraw_Result;

// Struct for a sequence of action_packages__action__ShapeDraw_Result.
typedef struct action_packages__action__ShapeDraw_Result__Sequence
{
  action_packages__action__ShapeDraw_Result * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} action_packages__action__ShapeDraw_Result__Sequence;


// Constants defined in the message

/// Struct defined in action/ShapeDraw in the package action_packages.
typedef struct action_packages__action__ShapeDraw_Feedback
{
  int64_t side_complete;
  int64_t percentage_complete;
} action_packages__action__ShapeDraw_Feedback;

// Struct for a sequence of action_packages__action__ShapeDraw_Feedback.
typedef struct action_packages__action__ShapeDraw_Feedback__Sequence
{
  action_packages__action__ShapeDraw_Feedback * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} action_packages__action__ShapeDraw_Feedback__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'goal_id'
#include "unique_identifier_msgs/msg/detail/uuid__struct.h"
// Member 'goal'
#include "action_packages/action/detail/shape_draw__struct.h"

/// Struct defined in action/ShapeDraw in the package action_packages.
typedef struct action_packages__action__ShapeDraw_SendGoal_Request
{
  unique_identifier_msgs__msg__UUID goal_id;
  action_packages__action__ShapeDraw_Goal goal;
} action_packages__action__ShapeDraw_SendGoal_Request;

// Struct for a sequence of action_packages__action__ShapeDraw_SendGoal_Request.
typedef struct action_packages__action__ShapeDraw_SendGoal_Request__Sequence
{
  action_packages__action__ShapeDraw_SendGoal_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} action_packages__action__ShapeDraw_SendGoal_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'stamp'
#include "builtin_interfaces/msg/detail/time__struct.h"

/// Struct defined in action/ShapeDraw in the package action_packages.
typedef struct action_packages__action__ShapeDraw_SendGoal_Response
{
  bool accepted;
  builtin_interfaces__msg__Time stamp;
} action_packages__action__ShapeDraw_SendGoal_Response;

// Struct for a sequence of action_packages__action__ShapeDraw_SendGoal_Response.
typedef struct action_packages__action__ShapeDraw_SendGoal_Response__Sequence
{
  action_packages__action__ShapeDraw_SendGoal_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} action_packages__action__ShapeDraw_SendGoal_Response__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'goal_id'
// already included above
// #include "unique_identifier_msgs/msg/detail/uuid__struct.h"

/// Struct defined in action/ShapeDraw in the package action_packages.
typedef struct action_packages__action__ShapeDraw_GetResult_Request
{
  unique_identifier_msgs__msg__UUID goal_id;
} action_packages__action__ShapeDraw_GetResult_Request;

// Struct for a sequence of action_packages__action__ShapeDraw_GetResult_Request.
typedef struct action_packages__action__ShapeDraw_GetResult_Request__Sequence
{
  action_packages__action__ShapeDraw_GetResult_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} action_packages__action__ShapeDraw_GetResult_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'result'
// already included above
// #include "action_packages/action/detail/shape_draw__struct.h"

/// Struct defined in action/ShapeDraw in the package action_packages.
typedef struct action_packages__action__ShapeDraw_GetResult_Response
{
  int8_t status;
  action_packages__action__ShapeDraw_Result result;
} action_packages__action__ShapeDraw_GetResult_Response;

// Struct for a sequence of action_packages__action__ShapeDraw_GetResult_Response.
typedef struct action_packages__action__ShapeDraw_GetResult_Response__Sequence
{
  action_packages__action__ShapeDraw_GetResult_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} action_packages__action__ShapeDraw_GetResult_Response__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'goal_id'
// already included above
// #include "unique_identifier_msgs/msg/detail/uuid__struct.h"
// Member 'feedback'
// already included above
// #include "action_packages/action/detail/shape_draw__struct.h"

/// Struct defined in action/ShapeDraw in the package action_packages.
typedef struct action_packages__action__ShapeDraw_FeedbackMessage
{
  unique_identifier_msgs__msg__UUID goal_id;
  action_packages__action__ShapeDraw_Feedback feedback;
} action_packages__action__ShapeDraw_FeedbackMessage;

// Struct for a sequence of action_packages__action__ShapeDraw_FeedbackMessage.
typedef struct action_packages__action__ShapeDraw_FeedbackMessage__Sequence
{
  action_packages__action__ShapeDraw_FeedbackMessage * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} action_packages__action__ShapeDraw_FeedbackMessage__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // ACTION_PACKAGES__ACTION__DETAIL__SHAPE_DRAW__STRUCT_H_
