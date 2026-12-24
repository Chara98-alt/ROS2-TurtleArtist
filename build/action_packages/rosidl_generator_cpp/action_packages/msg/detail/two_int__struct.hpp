// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from action_packages:msg/TwoInt.idl
// generated code does not contain a copyright notice

#ifndef ACTION_PACKAGES__MSG__DETAIL__TWO_INT__STRUCT_HPP_
#define ACTION_PACKAGES__MSG__DETAIL__TWO_INT__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


#ifndef _WIN32
# define DEPRECATED__action_packages__msg__TwoInt __attribute__((deprecated))
#else
# define DEPRECATED__action_packages__msg__TwoInt __declspec(deprecated)
#endif

namespace action_packages
{

namespace msg
{

// message struct
template<class ContainerAllocator>
struct TwoInt_
{
  using Type = TwoInt_<ContainerAllocator>;

  explicit TwoInt_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->dist = 0;
      this->shapes = 0;
    }
  }

  explicit TwoInt_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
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
    action_packages::msg::TwoInt_<ContainerAllocator> *;
  using ConstRawPtr =
    const action_packages::msg::TwoInt_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<action_packages::msg::TwoInt_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<action_packages::msg::TwoInt_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      action_packages::msg::TwoInt_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<action_packages::msg::TwoInt_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      action_packages::msg::TwoInt_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<action_packages::msg::TwoInt_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<action_packages::msg::TwoInt_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<action_packages::msg::TwoInt_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__action_packages__msg__TwoInt
    std::shared_ptr<action_packages::msg::TwoInt_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__action_packages__msg__TwoInt
    std::shared_ptr<action_packages::msg::TwoInt_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const TwoInt_ & other) const
  {
    if (this->dist != other.dist) {
      return false;
    }
    if (this->shapes != other.shapes) {
      return false;
    }
    return true;
  }
  bool operator!=(const TwoInt_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct TwoInt_

// alias to use template instance with default allocator
using TwoInt =
  action_packages::msg::TwoInt_<std::allocator<void>>;

// constant definitions

}  // namespace msg

}  // namespace action_packages

#endif  // ACTION_PACKAGES__MSG__DETAIL__TWO_INT__STRUCT_HPP_
