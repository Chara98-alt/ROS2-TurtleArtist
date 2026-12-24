#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};


#[link(name = "action_packages__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__action_packages__msg__TwoInt() -> *const std::ffi::c_void;
}

#[link(name = "action_packages__rosidl_generator_c")]
extern "C" {
    fn action_packages__msg__TwoInt__init(msg: *mut TwoInt) -> bool;
    fn action_packages__msg__TwoInt__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<TwoInt>, size: usize) -> bool;
    fn action_packages__msg__TwoInt__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<TwoInt>);
    fn action_packages__msg__TwoInt__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<TwoInt>, out_seq: *mut rosidl_runtime_rs::Sequence<TwoInt>) -> bool;
}

// Corresponds to action_packages__msg__TwoInt
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct TwoInt {

    // This member is not documented.
    #[allow(missing_docs)]
    pub dist: i16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub shapes: i16,

}



impl Default for TwoInt {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !action_packages__msg__TwoInt__init(&mut msg as *mut _) {
        panic!("Call to action_packages__msg__TwoInt__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for TwoInt {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__msg__TwoInt__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__msg__TwoInt__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__msg__TwoInt__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for TwoInt {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for TwoInt where Self: Sized {
  const TYPE_NAME: &'static str = "action_packages/msg/TwoInt";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__action_packages__msg__TwoInt() }
  }
}


