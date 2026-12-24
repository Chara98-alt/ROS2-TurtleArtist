// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from action_packages:msg/TwoInt.idl
// generated code does not contain a copyright notice

#ifndef ACTION_PACKAGES__MSG__DETAIL__TWO_INT__BUILDER_HPP_
#define ACTION_PACKAGES__MSG__DETAIL__TWO_INT__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "action_packages/msg/detail/two_int__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace action_packages
{

namespace msg
{

namespace builder
{

class Init_TwoInt_shapes
{
public:
  explicit Init_TwoInt_shapes(::action_packages::msg::TwoInt & msg)
  : msg_(msg)
  {}
  ::action_packages::msg::TwoInt shapes(::action_packages::msg::TwoInt::_shapes_type arg)
  {
    msg_.shapes = std::move(arg);
    return std::move(msg_);
  }

private:
  ::action_packages::msg::TwoInt msg_;
};

class Init_TwoInt_dist
{
public:
  Init_TwoInt_dist()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_TwoInt_shapes dist(::action_packages::msg::TwoInt::_dist_type arg)
  {
    msg_.dist = std::move(arg);
    return Init_TwoInt_shapes(msg_);
  }

private:
  ::action_packages::msg::TwoInt msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::action_packages::msg::TwoInt>()
{
  return action_packages::msg::builder::Init_TwoInt_dist();
}

}  // namespace action_packages

#endif  // ACTION_PACKAGES__MSG__DETAIL__TWO_INT__BUILDER_HPP_
