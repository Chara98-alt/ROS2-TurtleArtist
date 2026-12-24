# generated from rosidl_cmake/cmake/rosidl_cmake_aggregate_target-extras.cmake.in

# Create a convenience aggregate target action_packages::action_packages
# that links all generated interface targets, so downstream packages can use
# a single modern CMake target name instead of ${action_packages_TARGETS}.
if(action_packages_TARGETS AND NOT TARGET action_packages::action_packages)
  add_library(action_packages::action_packages INTERFACE IMPORTED)
  set_target_properties(action_packages::action_packages PROPERTIES
    INTERFACE_LINK_LIBRARIES "${action_packages_TARGETS}")
endif()
