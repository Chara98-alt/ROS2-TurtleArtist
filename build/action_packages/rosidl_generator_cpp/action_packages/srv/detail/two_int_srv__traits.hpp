// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from action_packages:srv/TwoIntSrv.idl
// generated code does not contain a copyright notice

#ifndef ACTION_PACKAGES__SRV__DETAIL__TWO_INT_SRV__TRAITS_HPP_
#define ACTION_PACKAGES__SRV__DETAIL__TWO_INT_SRV__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "action_packages/srv/detail/two_int_srv__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace action_packages
{

namespace srv
{

inline void to_flow_style_yaml(
  const TwoIntSrv_Request & msg,
  std::ostream & out)
{
  (void)msg;
  out << "null";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const TwoIntSrv_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  (void)msg;
  (void)indentation;
  out << "null\n";
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const TwoIntSrv_Request & msg, bool use_flow_style = false)
{
  std::ostringstream out;
  if (use_flow_style) {
    to_flow_style_yaml(msg, out);
  } else {
    to_block_style_yaml(msg, out);
  }
  return out.str();
}

}  // namespace srv

}  // namespace action_packages

namespace rosidl_generator_traits
{

[[deprecated("use action_packages::srv::to_block_style_yaml() instead")]]
inline void to_yaml(
  const action_packages::srv::TwoIntSrv_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  action_packages::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use action_packages::srv::to_yaml() instead")]]
inline std::string to_yaml(const action_packages::srv::TwoIntSrv_Request & msg)
{
  return action_packages::srv::to_yaml(msg);
}

template<>
inline const char * data_type<action_packages::srv::TwoIntSrv_Request>()
{
  return "action_packages::srv::TwoIntSrv_Request";
}

template<>
inline const char * name<action_packages::srv::TwoIntSrv_Request>()
{
  return "action_packages/srv/TwoIntSrv_Request";
}

template<>
struct has_fixed_size<action_packages::srv::TwoIntSrv_Request>
  : std::integral_constant<bool, true> {};

template<>
struct has_bounded_size<action_packages::srv::TwoIntSrv_Request>
  : std::integral_constant<bool, true> {};

template<>
struct is_message<action_packages::srv::TwoIntSrv_Request>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace action_packages
{

namespace srv
{

inline void to_flow_style_yaml(
  const TwoIntSrv_Response & msg,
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
  const TwoIntSrv_Response & msg,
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

inline std::string to_yaml(const TwoIntSrv_Response & msg, bool use_flow_style = false)
{
  std::ostringstream out;
  if (use_flow_style) {
    to_flow_style_yaml(msg, out);
  } else {
    to_block_style_yaml(msg, out);
  }
  return out.str();
}

}  // namespace srv

}  // namespace action_packages

namespace rosidl_generator_traits
{

[[deprecated("use action_packages::srv::to_block_style_yaml() instead")]]
inline void to_yaml(
  const action_packages::srv::TwoIntSrv_Response & msg,
  std::ostream & out, size_t indentation = 0)
{
  action_packages::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use action_packages::srv::to_yaml() instead")]]
inline std::string to_yaml(const action_packages::srv::TwoIntSrv_Response & msg)
{
  return action_packages::srv::to_yaml(msg);
}

template<>
inline const char * data_type<action_packages::srv::TwoIntSrv_Response>()
{
  return "action_packages::srv::TwoIntSrv_Response";
}

template<>
inline const char * name<action_packages::srv::TwoIntSrv_Response>()
{
  return "action_packages/srv/TwoIntSrv_Response";
}

template<>
struct has_fixed_size<action_packages::srv::TwoIntSrv_Response>
  : std::integral_constant<bool, true> {};

template<>
struct has_bounded_size<action_packages::srv::TwoIntSrv_Response>
  : std::integral_constant<bool, true> {};

template<>
struct is_message<action_packages::srv::TwoIntSrv_Response>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace rosidl_generator_traits
{

template<>
inline const char * data_type<action_packages::srv::TwoIntSrv>()
{
  return "action_packages::srv::TwoIntSrv";
}

template<>
inline const char * name<action_packages::srv::TwoIntSrv>()
{
  return "action_packages/srv/TwoIntSrv";
}

template<>
struct has_fixed_size<action_packages::srv::TwoIntSrv>
  : std::integral_constant<
    bool,
    has_fixed_size<action_packages::srv::TwoIntSrv_Request>::value &&
    has_fixed_size<action_packages::srv::TwoIntSrv_Response>::value
  >
{
};

template<>
struct has_bounded_size<action_packages::srv::TwoIntSrv>
  : std::integral_constant<
    bool,
    has_bounded_size<action_packages::srv::TwoIntSrv_Request>::value &&
    has_bounded_size<action_packages::srv::TwoIntSrv_Response>::value
  >
{
};

template<>
struct is_service<action_packages::srv::TwoIntSrv>
  : std::true_type
{
};

template<>
struct is_service_request<action_packages::srv::TwoIntSrv_Request>
  : std::true_type
{
};

template<>
struct is_service_response<action_packages::srv::TwoIntSrv_Response>
  : std::true_type
{
};

}  // namespace rosidl_generator_traits

#endif  // ACTION_PACKAGES__SRV__DETAIL__TWO_INT_SRV__TRAITS_HPP_
