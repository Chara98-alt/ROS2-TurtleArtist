// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from action_packages:action/ShapeDraw.idl
// generated code does not contain a copyright notice

#ifndef ACTION_PACKAGES__ACTION__DETAIL__SHAPE_DRAW__BUILDER_HPP_
#define ACTION_PACKAGES__ACTION__DETAIL__SHAPE_DRAW__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "action_packages/action/detail/shape_draw__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace action_packages
{

namespace action
{

namespace builder
{

class Init_ShapeDraw_Goal_side_size
{
public:
  explicit Init_ShapeDraw_Goal_side_size(::action_packages::action::ShapeDraw_Goal & msg)
  : msg_(msg)
  {}
  ::action_packages::action::ShapeDraw_Goal side_size(::action_packages::action::ShapeDraw_Goal::_side_size_type arg)
  {
    msg_.side_size = std::move(arg);
    return std::move(msg_);
  }

private:
  ::action_packages::action::ShapeDraw_Goal msg_;
};

class Init_ShapeDraw_Goal_shape_name
{
public:
  Init_ShapeDraw_Goal_shape_name()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ShapeDraw_Goal_side_size shape_name(::action_packages::action::ShapeDraw_Goal::_shape_name_type arg)
  {
    msg_.shape_name = std::move(arg);
    return Init_ShapeDraw_Goal_side_size(msg_);
  }

private:
  ::action_packages::action::ShapeDraw_Goal msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::action_packages::action::ShapeDraw_Goal>()
{
  return action_packages::action::builder::Init_ShapeDraw_Goal_shape_name();
}

}  // namespace action_packages


namespace action_packages
{

namespace action
{

namespace builder
{

class Init_ShapeDraw_Result_shape_name_complete
{
public:
  Init_ShapeDraw_Result_shape_name_complete()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::action_packages::action::ShapeDraw_Result shape_name_complete(::action_packages::action::ShapeDraw_Result::_shape_name_complete_type arg)
  {
    msg_.shape_name_complete = std::move(arg);
    return std::move(msg_);
  }

private:
  ::action_packages::action::ShapeDraw_Result msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::action_packages::action::ShapeDraw_Result>()
{
  return action_packages::action::builder::Init_ShapeDraw_Result_shape_name_complete();
}

}  // namespace action_packages


namespace action_packages
{

namespace action
{

namespace builder
{

class Init_ShapeDraw_Feedback_percentage_complete
{
public:
  explicit Init_ShapeDraw_Feedback_percentage_complete(::action_packages::action::ShapeDraw_Feedback & msg)
  : msg_(msg)
  {}
  ::action_packages::action::ShapeDraw_Feedback percentage_complete(::action_packages::action::ShapeDraw_Feedback::_percentage_complete_type arg)
  {
    msg_.percentage_complete = std::move(arg);
    return std::move(msg_);
  }

private:
  ::action_packages::action::ShapeDraw_Feedback msg_;
};

class Init_ShapeDraw_Feedback_side_complete
{
public:
  Init_ShapeDraw_Feedback_side_complete()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ShapeDraw_Feedback_percentage_complete side_complete(::action_packages::action::ShapeDraw_Feedback::_side_complete_type arg)
  {
    msg_.side_complete = std::move(arg);
    return Init_ShapeDraw_Feedback_percentage_complete(msg_);
  }

private:
  ::action_packages::action::ShapeDraw_Feedback msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::action_packages::action::ShapeDraw_Feedback>()
{
  return action_packages::action::builder::Init_ShapeDraw_Feedback_side_complete();
}

}  // namespace action_packages


namespace action_packages
{

namespace action
{

namespace builder
{

class Init_ShapeDraw_SendGoal_Request_goal
{
public:
  explicit Init_ShapeDraw_SendGoal_Request_goal(::action_packages::action::ShapeDraw_SendGoal_Request & msg)
  : msg_(msg)
  {}
  ::action_packages::action::ShapeDraw_SendGoal_Request goal(::action_packages::action::ShapeDraw_SendGoal_Request::_goal_type arg)
  {
    msg_.goal = std::move(arg);
    return std::move(msg_);
  }

private:
  ::action_packages::action::ShapeDraw_SendGoal_Request msg_;
};

class Init_ShapeDraw_SendGoal_Request_goal_id
{
public:
  Init_ShapeDraw_SendGoal_Request_goal_id()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ShapeDraw_SendGoal_Request_goal goal_id(::action_packages::action::ShapeDraw_SendGoal_Request::_goal_id_type arg)
  {
    msg_.goal_id = std::move(arg);
    return Init_ShapeDraw_SendGoal_Request_goal(msg_);
  }

private:
  ::action_packages::action::ShapeDraw_SendGoal_Request msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::action_packages::action::ShapeDraw_SendGoal_Request>()
{
  return action_packages::action::builder::Init_ShapeDraw_SendGoal_Request_goal_id();
}

}  // namespace action_packages


namespace action_packages
{

namespace action
{

namespace builder
{

class Init_ShapeDraw_SendGoal_Response_stamp
{
public:
  explicit Init_ShapeDraw_SendGoal_Response_stamp(::action_packages::action::ShapeDraw_SendGoal_Response & msg)
  : msg_(msg)
  {}
  ::action_packages::action::ShapeDraw_SendGoal_Response stamp(::action_packages::action::ShapeDraw_SendGoal_Response::_stamp_type arg)
  {
    msg_.stamp = std::move(arg);
    return std::move(msg_);
  }

private:
  ::action_packages::action::ShapeDraw_SendGoal_Response msg_;
};

class Init_ShapeDraw_SendGoal_Response_accepted
{
public:
  Init_ShapeDraw_SendGoal_Response_accepted()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ShapeDraw_SendGoal_Response_stamp accepted(::action_packages::action::ShapeDraw_SendGoal_Response::_accepted_type arg)
  {
    msg_.accepted = std::move(arg);
    return Init_ShapeDraw_SendGoal_Response_stamp(msg_);
  }

private:
  ::action_packages::action::ShapeDraw_SendGoal_Response msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::action_packages::action::ShapeDraw_SendGoal_Response>()
{
  return action_packages::action::builder::Init_ShapeDraw_SendGoal_Response_accepted();
}

}  // namespace action_packages


namespace action_packages
{

namespace action
{

namespace builder
{

class Init_ShapeDraw_GetResult_Request_goal_id
{
public:
  Init_ShapeDraw_GetResult_Request_goal_id()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::action_packages::action::ShapeDraw_GetResult_Request goal_id(::action_packages::action::ShapeDraw_GetResult_Request::_goal_id_type arg)
  {
    msg_.goal_id = std::move(arg);
    return std::move(msg_);
  }

private:
  ::action_packages::action::ShapeDraw_GetResult_Request msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::action_packages::action::ShapeDraw_GetResult_Request>()
{
  return action_packages::action::builder::Init_ShapeDraw_GetResult_Request_goal_id();
}

}  // namespace action_packages


namespace action_packages
{

namespace action
{

namespace builder
{

class Init_ShapeDraw_GetResult_Response_result
{
public:
  explicit Init_ShapeDraw_GetResult_Response_result(::action_packages::action::ShapeDraw_GetResult_Response & msg)
  : msg_(msg)
  {}
  ::action_packages::action::ShapeDraw_GetResult_Response result(::action_packages::action::ShapeDraw_GetResult_Response::_result_type arg)
  {
    msg_.result = std::move(arg);
    return std::move(msg_);
  }

private:
  ::action_packages::action::ShapeDraw_GetResult_Response msg_;
};

class Init_ShapeDraw_GetResult_Response_status
{
public:
  Init_ShapeDraw_GetResult_Response_status()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ShapeDraw_GetResult_Response_result status(::action_packages::action::ShapeDraw_GetResult_Response::_status_type arg)
  {
    msg_.status = std::move(arg);
    return Init_ShapeDraw_GetResult_Response_result(msg_);
  }

private:
  ::action_packages::action::ShapeDraw_GetResult_Response msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::action_packages::action::ShapeDraw_GetResult_Response>()
{
  return action_packages::action::builder::Init_ShapeDraw_GetResult_Response_status();
}

}  // namespace action_packages


namespace action_packages
{

namespace action
{

namespace builder
{

class Init_ShapeDraw_FeedbackMessage_feedback
{
public:
  explicit Init_ShapeDraw_FeedbackMessage_feedback(::action_packages::action::ShapeDraw_FeedbackMessage & msg)
  : msg_(msg)
  {}
  ::action_packages::action::ShapeDraw_FeedbackMessage feedback(::action_packages::action::ShapeDraw_FeedbackMessage::_feedback_type arg)
  {
    msg_.feedback = std::move(arg);
    return std::move(msg_);
  }

private:
  ::action_packages::action::ShapeDraw_FeedbackMessage msg_;
};

class Init_ShapeDraw_FeedbackMessage_goal_id
{
public:
  Init_ShapeDraw_FeedbackMessage_goal_id()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ShapeDraw_FeedbackMessage_feedback goal_id(::action_packages::action::ShapeDraw_FeedbackMessage::_goal_id_type arg)
  {
    msg_.goal_id = std::move(arg);
    return Init_ShapeDraw_FeedbackMessage_feedback(msg_);
  }

private:
  ::action_packages::action::ShapeDraw_FeedbackMessage msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::action_packages::action::ShapeDraw_FeedbackMessage>()
{
  return action_packages::action::builder::Init_ShapeDraw_FeedbackMessage_goal_id();
}

}  // namespace action_packages

#endif  // ACTION_PACKAGES__ACTION__DETAIL__SHAPE_DRAW__BUILDER_HPP_
