// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from action_packages:msg/TwoInt.idl
// generated code does not contain a copyright notice

#ifndef ACTION_PACKAGES__MSG__DETAIL__TWO_INT__TRAITS_HPP_
#define ACTION_PACKAGES__MSG__DETAIL__TWO_INT__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "action_packages/msg/detail/two_int__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace action_packages
{

namespace msg
{

inline void to_flow_style_yaml(
  const TwoInt & msg,
  std::ostream & out)
{
  out << "{";
  // member: dist
  {
    out << "dist: ";
    rosidl_generator_traits::value_to_yaml(msg.dist, out);
    out << ", ";
  }

  // member: shapes
  {
    out << "shapes: ";
    rosidl_generator_traits::value_to_yaml(msg.shapes, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const TwoInt & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: dist
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "dist: ";
    rosidl_generator_traits::value_to_yaml(msg.dist, out);
    out << "\n";
  }

  // member: shapes
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "shapes: ";
    rosidl_generator_traits::value_to_yaml(msg.shapes, out);
    out << "\n";
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const TwoInt & msg, bool use_flow_style = false)
{
  std::ostringstream out;
  if (use_flow_style) {
    to_flow_style_yaml(msg, out);
  } else {
    to_block_style_yaml(msg, out);
  }
  return out.str();
}

}  // namespace msg

}  // namespace action_packages

namespace rosidl_generator_traits
{

[[deprecated("use action_packages::msg::to_block_style_yaml() instead")]]
inline void to_yaml(
  const action_packages::msg::TwoInt & msg,
  std::ostream & out, size_t indentation = 0)
{
  action_packages::msg::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use action_packages::msg::to_yaml() instead")]]
inline std::string to_yaml(const action_packages::msg::TwoInt & msg)
{
  return action_packages::msg::to_yaml(msg);
}

template<>
inline const char * data_type<action_packages::msg::TwoInt>()
{
  return "action_packages::msg::TwoInt";
}

template<>
inline const char * name<action_packages::msg::TwoInt>()
{
  return "action_packages/msg/TwoInt";
}

template<>
struct has_fixed_size<action_packages::msg::TwoInt>
  : std::integral_constant<bool, true> {};

template<>
struct has_bounded_size<action_packages::msg::TwoInt>
  : std::integral_constant<bool, true> {};

template<>
struct is_message<action_packages::msg::TwoInt>
  : std::true_type {};

}  // namespace rosidl_generator_traits

#endif  // ACTION_PACKAGES__MSG__DETAIL__TWO_INT__TRAITS_HPP_
