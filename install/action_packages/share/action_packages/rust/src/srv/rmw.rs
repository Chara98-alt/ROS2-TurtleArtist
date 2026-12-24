#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



#[link(name = "action_packages__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__action_packages__srv__TwoIntSrv_Request() -> *const std::ffi::c_void;
}

#[link(name = "action_packages__rosidl_generator_c")]
extern "C" {
    fn action_packages__srv__TwoIntSrv_Request__init(msg: *mut TwoIntSrv_Request) -> bool;
    fn action_packages__srv__TwoIntSrv_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<TwoIntSrv_Request>, size: usize) -> bool;
    fn action_packages__srv__TwoIntSrv_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<TwoIntSrv_Request>);
    fn action_packages__srv__TwoIntSrv_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<TwoIntSrv_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<TwoIntSrv_Request>) -> bool;
}

// Corresponds to action_packages__srv__TwoIntSrv_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct TwoIntSrv_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for TwoIntSrv_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !action_packages__srv__TwoIntSrv_Request__init(&mut msg as *mut _) {
        panic!("Call to action_packages__srv__TwoIntSrv_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for TwoIntSrv_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__srv__TwoIntSrv_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__srv__TwoIntSrv_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__srv__TwoIntSrv_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for TwoIntSrv_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for TwoIntSrv_Request where Self: Sized {
  const TYPE_NAME: &'static str = "action_packages/srv/TwoIntSrv_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__action_packages__srv__TwoIntSrv_Request() }
  }
}


#[link(name = "action_packages__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__action_packages__srv__TwoIntSrv_Response() -> *const std::ffi::c_void;
}

#[link(name = "action_packages__rosidl_generator_c")]
extern "C" {
    fn action_packages__srv__TwoIntSrv_Response__init(msg: *mut TwoIntSrv_Response) -> bool;
    fn action_packages__srv__TwoIntSrv_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<TwoIntSrv_Response>, size: usize) -> bool;
    fn action_packages__srv__TwoIntSrv_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<TwoIntSrv_Response>);
    fn action_packages__srv__TwoIntSrv_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<TwoIntSrv_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<TwoIntSrv_Response>) -> bool;
}

// Corresponds to action_packages__srv__TwoIntSrv_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct TwoIntSrv_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub dist: i16,


    // This member is not documented.
    #[allow(missing_docs)]
    pub shapes: i16,

}



impl Default for TwoIntSrv_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !action_packages__srv__TwoIntSrv_Response__init(&mut msg as *mut _) {
        panic!("Call to action_packages__srv__TwoIntSrv_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for TwoIntSrv_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__srv__TwoIntSrv_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__srv__TwoIntSrv_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__srv__TwoIntSrv_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for TwoIntSrv_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for TwoIntSrv_Response where Self: Sized {
  const TYPE_NAME: &'static str = "action_packages/srv/TwoIntSrv_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__action_packages__srv__TwoIntSrv_Response() }
  }
}






#[link(name = "action_packages__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__action_packages__srv__TwoIntSrv() -> *const std::ffi::c_void;
}

// Corresponds to action_packages__srv__TwoIntSrv
#[allow(missing_docs, non_camel_case_types)]
pub struct TwoIntSrv;

impl rosidl_runtime_rs::Service for TwoIntSrv {
    type Request = TwoIntSrv_Request;
    type Response = TwoIntSrv_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__action_packages__srv__TwoIntSrv() }
    }
}


