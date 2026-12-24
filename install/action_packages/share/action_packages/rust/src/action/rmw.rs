
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};


#[link(name = "action_packages__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__action_packages__action__ShapeDraw_Goal() -> *const std::ffi::c_void;
}

#[link(name = "action_packages__rosidl_generator_c")]
extern "C" {
    fn action_packages__action__ShapeDraw_Goal__init(msg: *mut ShapeDraw_Goal) -> bool;
    fn action_packages__action__ShapeDraw_Goal__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_Goal>, size: usize) -> bool;
    fn action_packages__action__ShapeDraw_Goal__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_Goal>);
    fn action_packages__action__ShapeDraw_Goal__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ShapeDraw_Goal>, out_seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_Goal>) -> bool;
}

// Corresponds to action_packages__action__ShapeDraw_Goal
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ShapeDraw_Goal {

    // This member is not documented.
    #[allow(missing_docs)]
    pub shape_name: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub side_size: i64,

}



impl Default for ShapeDraw_Goal {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !action_packages__action__ShapeDraw_Goal__init(&mut msg as *mut _) {
        panic!("Call to action_packages__action__ShapeDraw_Goal__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ShapeDraw_Goal {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_Goal__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_Goal__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_Goal__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ShapeDraw_Goal {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ShapeDraw_Goal where Self: Sized {
  const TYPE_NAME: &'static str = "action_packages/action/ShapeDraw_Goal";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__action_packages__action__ShapeDraw_Goal() }
  }
}


#[link(name = "action_packages__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__action_packages__action__ShapeDraw_Result() -> *const std::ffi::c_void;
}

#[link(name = "action_packages__rosidl_generator_c")]
extern "C" {
    fn action_packages__action__ShapeDraw_Result__init(msg: *mut ShapeDraw_Result) -> bool;
    fn action_packages__action__ShapeDraw_Result__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_Result>, size: usize) -> bool;
    fn action_packages__action__ShapeDraw_Result__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_Result>);
    fn action_packages__action__ShapeDraw_Result__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ShapeDraw_Result>, out_seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_Result>) -> bool;
}

// Corresponds to action_packages__action__ShapeDraw_Result
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ShapeDraw_Result {

    // This member is not documented.
    #[allow(missing_docs)]
    pub shape_name_complete: rosidl_runtime_rs::String,

}



impl Default for ShapeDraw_Result {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !action_packages__action__ShapeDraw_Result__init(&mut msg as *mut _) {
        panic!("Call to action_packages__action__ShapeDraw_Result__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ShapeDraw_Result {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_Result__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_Result__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_Result__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ShapeDraw_Result {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ShapeDraw_Result where Self: Sized {
  const TYPE_NAME: &'static str = "action_packages/action/ShapeDraw_Result";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__action_packages__action__ShapeDraw_Result() }
  }
}


#[link(name = "action_packages__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__action_packages__action__ShapeDraw_Feedback() -> *const std::ffi::c_void;
}

#[link(name = "action_packages__rosidl_generator_c")]
extern "C" {
    fn action_packages__action__ShapeDraw_Feedback__init(msg: *mut ShapeDraw_Feedback) -> bool;
    fn action_packages__action__ShapeDraw_Feedback__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_Feedback>, size: usize) -> bool;
    fn action_packages__action__ShapeDraw_Feedback__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_Feedback>);
    fn action_packages__action__ShapeDraw_Feedback__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ShapeDraw_Feedback>, out_seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_Feedback>) -> bool;
}

// Corresponds to action_packages__action__ShapeDraw_Feedback
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ShapeDraw_Feedback {

    // This member is not documented.
    #[allow(missing_docs)]
    pub side_complete: i64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub percentage_complete: i64,

}



impl Default for ShapeDraw_Feedback {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !action_packages__action__ShapeDraw_Feedback__init(&mut msg as *mut _) {
        panic!("Call to action_packages__action__ShapeDraw_Feedback__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ShapeDraw_Feedback {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_Feedback__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_Feedback__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_Feedback__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ShapeDraw_Feedback {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ShapeDraw_Feedback where Self: Sized {
  const TYPE_NAME: &'static str = "action_packages/action/ShapeDraw_Feedback";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__action_packages__action__ShapeDraw_Feedback() }
  }
}


#[link(name = "action_packages__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__action_packages__action__ShapeDraw_FeedbackMessage() -> *const std::ffi::c_void;
}

#[link(name = "action_packages__rosidl_generator_c")]
extern "C" {
    fn action_packages__action__ShapeDraw_FeedbackMessage__init(msg: *mut ShapeDraw_FeedbackMessage) -> bool;
    fn action_packages__action__ShapeDraw_FeedbackMessage__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_FeedbackMessage>, size: usize) -> bool;
    fn action_packages__action__ShapeDraw_FeedbackMessage__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_FeedbackMessage>);
    fn action_packages__action__ShapeDraw_FeedbackMessage__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ShapeDraw_FeedbackMessage>, out_seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_FeedbackMessage>) -> bool;
}

// Corresponds to action_packages__action__ShapeDraw_FeedbackMessage
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ShapeDraw_FeedbackMessage {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,


    // This member is not documented.
    #[allow(missing_docs)]
    pub feedback: super::super::action::rmw::ShapeDraw_Feedback,

}



impl Default for ShapeDraw_FeedbackMessage {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !action_packages__action__ShapeDraw_FeedbackMessage__init(&mut msg as *mut _) {
        panic!("Call to action_packages__action__ShapeDraw_FeedbackMessage__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ShapeDraw_FeedbackMessage {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_FeedbackMessage__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_FeedbackMessage__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_FeedbackMessage__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ShapeDraw_FeedbackMessage {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ShapeDraw_FeedbackMessage where Self: Sized {
  const TYPE_NAME: &'static str = "action_packages/action/ShapeDraw_FeedbackMessage";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__action_packages__action__ShapeDraw_FeedbackMessage() }
  }
}




#[link(name = "action_packages__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__action_packages__action__ShapeDraw_SendGoal_Request() -> *const std::ffi::c_void;
}

#[link(name = "action_packages__rosidl_generator_c")]
extern "C" {
    fn action_packages__action__ShapeDraw_SendGoal_Request__init(msg: *mut ShapeDraw_SendGoal_Request) -> bool;
    fn action_packages__action__ShapeDraw_SendGoal_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_SendGoal_Request>, size: usize) -> bool;
    fn action_packages__action__ShapeDraw_SendGoal_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_SendGoal_Request>);
    fn action_packages__action__ShapeDraw_SendGoal_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ShapeDraw_SendGoal_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_SendGoal_Request>) -> bool;
}

// Corresponds to action_packages__action__ShapeDraw_SendGoal_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ShapeDraw_SendGoal_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,


    // This member is not documented.
    #[allow(missing_docs)]
    pub goal: super::super::action::rmw::ShapeDraw_Goal,

}



impl Default for ShapeDraw_SendGoal_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !action_packages__action__ShapeDraw_SendGoal_Request__init(&mut msg as *mut _) {
        panic!("Call to action_packages__action__ShapeDraw_SendGoal_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ShapeDraw_SendGoal_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_SendGoal_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_SendGoal_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_SendGoal_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ShapeDraw_SendGoal_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ShapeDraw_SendGoal_Request where Self: Sized {
  const TYPE_NAME: &'static str = "action_packages/action/ShapeDraw_SendGoal_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__action_packages__action__ShapeDraw_SendGoal_Request() }
  }
}


#[link(name = "action_packages__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__action_packages__action__ShapeDraw_SendGoal_Response() -> *const std::ffi::c_void;
}

#[link(name = "action_packages__rosidl_generator_c")]
extern "C" {
    fn action_packages__action__ShapeDraw_SendGoal_Response__init(msg: *mut ShapeDraw_SendGoal_Response) -> bool;
    fn action_packages__action__ShapeDraw_SendGoal_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_SendGoal_Response>, size: usize) -> bool;
    fn action_packages__action__ShapeDraw_SendGoal_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_SendGoal_Response>);
    fn action_packages__action__ShapeDraw_SendGoal_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ShapeDraw_SendGoal_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_SendGoal_Response>) -> bool;
}

// Corresponds to action_packages__action__ShapeDraw_SendGoal_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ShapeDraw_SendGoal_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub accepted: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::rmw::Time,

}



impl Default for ShapeDraw_SendGoal_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !action_packages__action__ShapeDraw_SendGoal_Response__init(&mut msg as *mut _) {
        panic!("Call to action_packages__action__ShapeDraw_SendGoal_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ShapeDraw_SendGoal_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_SendGoal_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_SendGoal_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_SendGoal_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ShapeDraw_SendGoal_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ShapeDraw_SendGoal_Response where Self: Sized {
  const TYPE_NAME: &'static str = "action_packages/action/ShapeDraw_SendGoal_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__action_packages__action__ShapeDraw_SendGoal_Response() }
  }
}


#[link(name = "action_packages__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__action_packages__action__ShapeDraw_GetResult_Request() -> *const std::ffi::c_void;
}

#[link(name = "action_packages__rosidl_generator_c")]
extern "C" {
    fn action_packages__action__ShapeDraw_GetResult_Request__init(msg: *mut ShapeDraw_GetResult_Request) -> bool;
    fn action_packages__action__ShapeDraw_GetResult_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_GetResult_Request>, size: usize) -> bool;
    fn action_packages__action__ShapeDraw_GetResult_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_GetResult_Request>);
    fn action_packages__action__ShapeDraw_GetResult_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ShapeDraw_GetResult_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_GetResult_Request>) -> bool;
}

// Corresponds to action_packages__action__ShapeDraw_GetResult_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ShapeDraw_GetResult_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,

}



impl Default for ShapeDraw_GetResult_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !action_packages__action__ShapeDraw_GetResult_Request__init(&mut msg as *mut _) {
        panic!("Call to action_packages__action__ShapeDraw_GetResult_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ShapeDraw_GetResult_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_GetResult_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_GetResult_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_GetResult_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ShapeDraw_GetResult_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ShapeDraw_GetResult_Request where Self: Sized {
  const TYPE_NAME: &'static str = "action_packages/action/ShapeDraw_GetResult_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__action_packages__action__ShapeDraw_GetResult_Request() }
  }
}


#[link(name = "action_packages__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__action_packages__action__ShapeDraw_GetResult_Response() -> *const std::ffi::c_void;
}

#[link(name = "action_packages__rosidl_generator_c")]
extern "C" {
    fn action_packages__action__ShapeDraw_GetResult_Response__init(msg: *mut ShapeDraw_GetResult_Response) -> bool;
    fn action_packages__action__ShapeDraw_GetResult_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_GetResult_Response>, size: usize) -> bool;
    fn action_packages__action__ShapeDraw_GetResult_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_GetResult_Response>);
    fn action_packages__action__ShapeDraw_GetResult_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ShapeDraw_GetResult_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<ShapeDraw_GetResult_Response>) -> bool;
}

// Corresponds to action_packages__action__ShapeDraw_GetResult_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ShapeDraw_GetResult_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub status: i8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub result: super::super::action::rmw::ShapeDraw_Result,

}



impl Default for ShapeDraw_GetResult_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !action_packages__action__ShapeDraw_GetResult_Response__init(&mut msg as *mut _) {
        panic!("Call to action_packages__action__ShapeDraw_GetResult_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ShapeDraw_GetResult_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_GetResult_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_GetResult_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { action_packages__action__ShapeDraw_GetResult_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ShapeDraw_GetResult_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ShapeDraw_GetResult_Response where Self: Sized {
  const TYPE_NAME: &'static str = "action_packages/action/ShapeDraw_GetResult_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__action_packages__action__ShapeDraw_GetResult_Response() }
  }
}






#[link(name = "action_packages__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__action_packages__action__ShapeDraw_SendGoal() -> *const std::ffi::c_void;
}

// Corresponds to action_packages__action__ShapeDraw_SendGoal
#[allow(missing_docs, non_camel_case_types)]
pub struct ShapeDraw_SendGoal;

impl rosidl_runtime_rs::Service for ShapeDraw_SendGoal {
    type Request = ShapeDraw_SendGoal_Request;
    type Response = ShapeDraw_SendGoal_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__action_packages__action__ShapeDraw_SendGoal() }
    }
}




#[link(name = "action_packages__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__action_packages__action__ShapeDraw_GetResult() -> *const std::ffi::c_void;
}

// Corresponds to action_packages__action__ShapeDraw_GetResult
#[allow(missing_docs, non_camel_case_types)]
pub struct ShapeDraw_GetResult;

impl rosidl_runtime_rs::Service for ShapeDraw_GetResult {
    type Request = ShapeDraw_GetResult_Request;
    type Response = ShapeDraw_GetResult_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__action_packages__action__ShapeDraw_GetResult() }
    }
}


