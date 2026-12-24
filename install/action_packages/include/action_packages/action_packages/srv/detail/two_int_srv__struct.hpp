// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from action_packages:srv/TwoIntSrv.idl
// generated code does not contain a copyright notice

#ifndef ACTION_PACKAGES__SRV__DETAIL__TWO_INT_SRV__STRUCT_HPP_
#define ACTION_PACKAGES__SRV__DETAIL__TWO_INT_SRV__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


#ifndef _WIN32
# define DEPRECATED__action_packages__srv__TwoIntSrv_Request __attribute__((deprecated))
#else
# define DEPRECATED__action_packages__srv__TwoIntSrv_Request __declspec(deprecated)
#endif

namespace action_packages
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct TwoIntSrv_Request_
{
  using Type = TwoIntSrv_Request_<ContainerAllocator>;

  explicit TwoIntSrv_Request_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->structure_needs_at_least_one_member = 0;
    }
  }

  explicit TwoIntSrv_Request_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    (void)_alloc;
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->structure_needs_at_least_one_member = 0;
    }
  }

  // field types and members
  using _structure_needs_at_least_one_member_type =
    uint8_t;
  _structure_needs_at_least_one_member_type structure_needs_at_least_one_member;


  // constant declarations

  // pointer types
  using RawPtr =
    action_packages::srv::TwoIntSrv_Request_<ContainerAllocator> *;
  using ConstRawPtr =
    const action_packages::srv::TwoIntSrv_Request_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<action_packages::srv::TwoIntSrv_Request_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<action_packages::srv::TwoIntSrv_Request_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      action_packages::srv::TwoIntSrv_Request_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<action_packages::srv::TwoIntSrv_Request_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      action_packages::srv::TwoIntSrv_Request_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<action_packages::srv::TwoIntSrv_Request_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<action_packages::srv::TwoIntSrv_Request_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<action_packages::srv::TwoIntSrv_Request_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__action_packages__srv__TwoIntSrv_Request
    std::shared_ptr<action_packages::srv::TwoIntSrv_Request_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__action_packages__srv__TwoIntSrv_Request
    std::shared_ptr<action_packages::srv::TwoIntSrv_Request_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const TwoIntSrv_Request_ & other) const
  {
    if (this->structure_needs_at_least_one_member != other.structure_needs_at_least_one_member) {
      return false;
    }
    return true;
  }
  bool operator!=(const TwoIntSrv_Request_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct TwoIntSrv_Request_

// alias to use template instance with default allocator
using TwoIntSrv_Request =
  action_packages::srv::TwoIntSrv_Request_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace action_packages


#ifndef _WIN32
# define DEPRECATED__action_packages__srv__TwoIntSrv_Response __attribute__((deprecated))
#else
# define DEPRECATED__action_packages__srv__TwoIntSrv_Response __declspec(deprecated)
#endif

namespace action_packages
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct TwoIntSrv_Response_
{
  using Type = TwoIntSrv_Response_<ContainerAllocator>;

  explicit TwoIntSrv_Response_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->dist = 0;
      this->shapes = 0;
    }
  }

  explicit TwoIntSrv_Response_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    (void)_alloc;
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->dist = 0;
      this->shapes = 0;
    }
  }

  // field types and members
  using _dist_type =
    int16_t;
  _dist_type dist;
  using _shapes_type =
    int16_t;
  _shapes_type shapes;

  // setters for named parameter idiom
  Type & set__dist(
    const int16_t & _arg)
  {
    this->dist = _arg;
    return *this;
  }
  Type & set__shapes(
    const int16_t & _arg)
  {
    this->shapes = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    action_packages::srv::TwoIntSrv_Response_<ContainerAllocator> *;
  using ConstRawPtr =
    const action_packages::srv::TwoIntSrv_Response_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<action_packages::srv::TwoIntSrv_Response_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<action_packages::srv::TwoIntSrv_Response_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      action_packages::srv::TwoIntSrv_Response_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<action_packages::srv::TwoIntSrv_Response_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      action_packages::srv::TwoIntSrv_Response_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<action_packages::srv::TwoIntSrv_Response_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<action_packages::srv::TwoIntSrv_Response_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<action_packages::srv::TwoIntSrv_Response_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__action_packages__srv__TwoIntSrv_Response
    std::shared_ptr<action_packages::srv::TwoIntSrv_Response_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__action_packages__srv__TwoIntSrv_Response
    std::shared_ptr<action_packages::srv::TwoIntSrv_Response_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const TwoIntSrv_Response_ & other) const
  {
    if (this->dist != other.dist) {
      return false;
    }
    if (this->shapes != other.shapes) {
      return false;
    }
    return true;
  }
  bool operator!=(const TwoIntSrv_Response_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct TwoIntSrv_Response_

// alias to use template instance with default allocator
using TwoIntSrv_Response =
  action_packages::srv::TwoIntSrv_Response_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace action_packages

namespace action_packages
{

namespace srv
{

struct TwoIntSrv
{
  using Request = action_packages::srv::TwoIntSrv_Request;
  using Response = action_packages::srv::TwoIntSrv_Response;
};

}  // namespace srv

}  // namespace action_packages

#endif  // ACTION_PACKAGES__SRV__DETAIL__TWO_INT_SRV__STRUCT_HPP_
