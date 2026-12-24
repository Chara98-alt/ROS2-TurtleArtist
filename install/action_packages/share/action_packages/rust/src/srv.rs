#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};




// Corresponds to action_packages__srv__TwoIntSrv_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct TwoIntSrv_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for TwoIntSrv_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::TwoIntSrv_Request::default())
  }
}

impl rosidl_runtime_rs::Message for TwoIntSrv_Request {
  type RmwMsg = super::srv::rmw::TwoIntSrv_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to action_packages__srv__TwoIntSrv_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::TwoIntSrv_Response::default())
  }
}

impl rosidl_runtime_rs::Message for TwoIntSrv_Response {
  type RmwMsg = super::srv::rmw::TwoIntSrv_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        dist: msg.dist,
        shapes: msg.shapes,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      dist: msg.dist,
      shapes: msg.shapes,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      dist: msg.dist,
      shapes: msg.shapes,
    }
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


