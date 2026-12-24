// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from action_packages:srv/TwoIntSrv.idl
// generated code does not contain a copyright notice

#ifndef ACTION_PACKAGES__SRV__DETAIL__TWO_INT_SRV__BUILDER_HPP_
#define ACTION_PACKAGES__SRV__DETAIL__TWO_INT_SRV__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "action_packages/srv/detail/two_int_srv__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace action_packages
{

namespace srv
{


}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::action_packages::srv::TwoIntSrv_Request>()
{
  return ::action_packages::srv::TwoIntSrv_Request(rosidl_runtime_cpp::MessageInitialization::ZERO);
}

}  // namespace action_packages


namespace action_packages
{

namespace srv
{

namespace builder
{

class Init_TwoIntSrv_Response_shapes
{
public:
  explicit Init_TwoIntSrv_Response_shapes(::action_packages::srv::TwoIntSrv_Response & msg)
  : msg_(msg)
  {}
  ::action_packages::srv::TwoIntSrv_Response shapes(::action_packages::srv::TwoIntSrv_Response::_shapes_type arg)
  {
    msg_.shapes = std::move(arg);
    return std::move(msg_);
  }

private:
  ::action_packages::srv::TwoIntSrv_Response msg_;
};

class Init_TwoIntSrv_Response_dist
{
public:
  Init_TwoIntSrv_Response_dist()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_TwoIntSrv_Response_shapes dist(::action_packages::srv::TwoIntSrv_Response::_dist_type arg)
  {
    msg_.dist = std::move(arg);
    return Init_TwoIntSrv_Response_shapes(msg_);
  }

private:
  ::action_packages::srv::TwoIntSrv_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::action_packages::srv::TwoIntSrv_Response>()
{
  return action_packages::srv::builder::Init_TwoIntSrv_Response_dist();
}

}  // namespace action_packages

#endif  // ACTION_PACKAGES__SRV__DETAIL__TWO_INT_SRV__BUILDER_HPP_
