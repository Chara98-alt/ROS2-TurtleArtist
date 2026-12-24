
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



// Corresponds to action_packages__action__ShapeDraw_Goal

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ShapeDraw_Goal {

    // This member is not documented.
    #[allow(missing_docs)]
    pub shape_name: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub side_size: i64,

}



impl Default for ShapeDraw_Goal {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::action::rmw::ShapeDraw_Goal::default())
  }
}

impl rosidl_runtime_rs::Message for ShapeDraw_Goal {
  type RmwMsg = super::action::rmw::ShapeDraw_Goal;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        shape_name: msg.shape_name.as_str().into(),
        side_size: msg.side_size,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        shape_name: msg.shape_name.as_str().into(),
      side_size: msg.side_size,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      shape_name: msg.shape_name.to_string(),
      side_size: msg.side_size,
    }
  }
}


// Corresponds to action_packages__action__ShapeDraw_Result

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ShapeDraw_Result {

    // This member is not documented.
    #[allow(missing_docs)]
    pub shape_name_complete: std::string::String,

}



impl Default for ShapeDraw_Result {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::action::rmw::ShapeDraw_Result::default())
  }
}

impl rosidl_runtime_rs::Message for ShapeDraw_Result {
  type RmwMsg = super::action::rmw::ShapeDraw_Result;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        shape_name_complete: msg.shape_name_complete.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        shape_name_complete: msg.shape_name_complete.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      shape_name_complete: msg.shape_name_complete.to_string(),
    }
  }
}


// Corresponds to action_packages__action__ShapeDraw_Feedback

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::action::rmw::ShapeDraw_Feedback::default())
  }
}

impl rosidl_runtime_rs::Message for ShapeDraw_Feedback {
  type RmwMsg = super::action::rmw::ShapeDraw_Feedback;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        side_complete: msg.side_complete,
        percentage_complete: msg.percentage_complete,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      side_complete: msg.side_complete,
      percentage_complete: msg.percentage_complete,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      side_complete: msg.side_complete,
      percentage_complete: msg.percentage_complete,
    }
  }
}


// Corresponds to action_packages__action__ShapeDraw_FeedbackMessage

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ShapeDraw_FeedbackMessage {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::UUID,


    // This member is not documented.
    #[allow(missing_docs)]
    pub feedback: super::action::ShapeDraw_Feedback,

}



impl Default for ShapeDraw_FeedbackMessage {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::action::rmw::ShapeDraw_FeedbackMessage::default())
  }
}

impl rosidl_runtime_rs::Message for ShapeDraw_FeedbackMessage {
  type RmwMsg = super::action::rmw::ShapeDraw_FeedbackMessage;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        goal_id: unique_identifier_msgs::msg::UUID::into_rmw_message(std::borrow::Cow::Owned(msg.goal_id)).into_owned(),
        feedback: super::action::ShapeDraw_Feedback::into_rmw_message(std::borrow::Cow::Owned(msg.feedback)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        goal_id: unique_identifier_msgs::msg::UUID::into_rmw_message(std::borrow::Cow::Borrowed(&msg.goal_id)).into_owned(),
        feedback: super::action::ShapeDraw_Feedback::into_rmw_message(std::borrow::Cow::Borrowed(&msg.feedback)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      goal_id: unique_identifier_msgs::msg::UUID::from_rmw_message(msg.goal_id),
      feedback: super::action::ShapeDraw_Feedback::from_rmw_message(msg.feedback),
    }
  }
}






// Corresponds to action_packages__action__ShapeDraw_SendGoal_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ShapeDraw_SendGoal_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::UUID,


    // This member is not documented.
    #[allow(missing_docs)]
    pub goal: super::action::ShapeDraw_Goal,

}



impl Default for ShapeDraw_SendGoal_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::action::rmw::ShapeDraw_SendGoal_Request::default())
  }
}

impl rosidl_runtime_rs::Message for ShapeDraw_SendGoal_Request {
  type RmwMsg = super::action::rmw::ShapeDraw_SendGoal_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        goal_id: unique_identifier_msgs::msg::UUID::into_rmw_message(std::borrow::Cow::Owned(msg.goal_id)).into_owned(),
        goal: super::action::ShapeDraw_Goal::into_rmw_message(std::borrow::Cow::Owned(msg.goal)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        goal_id: unique_identifier_msgs::msg::UUID::into_rmw_message(std::borrow::Cow::Borrowed(&msg.goal_id)).into_owned(),
        goal: super::action::ShapeDraw_Goal::into_rmw_message(std::borrow::Cow::Borrowed(&msg.goal)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      goal_id: unique_identifier_msgs::msg::UUID::from_rmw_message(msg.goal_id),
      goal: super::action::ShapeDraw_Goal::from_rmw_message(msg.goal),
    }
  }
}


// Corresponds to action_packages__action__ShapeDraw_SendGoal_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ShapeDraw_SendGoal_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub accepted: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::Time,

}



impl Default for ShapeDraw_SendGoal_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::action::rmw::ShapeDraw_SendGoal_Response::default())
  }
}

impl rosidl_runtime_rs::Message for ShapeDraw_SendGoal_Response {
  type RmwMsg = super::action::rmw::ShapeDraw_SendGoal_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        accepted: msg.accepted,
        stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Owned(msg.stamp)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      accepted: msg.accepted,
        stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Borrowed(&msg.stamp)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      accepted: msg.accepted,
      stamp: builtin_interfaces::msg::Time::from_rmw_message(msg.stamp),
    }
  }
}


// Corresponds to action_packages__action__ShapeDraw_GetResult_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ShapeDraw_GetResult_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::UUID,

}



impl Default for ShapeDraw_GetResult_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::action::rmw::ShapeDraw_GetResult_Request::default())
  }
}

impl rosidl_runtime_rs::Message for ShapeDraw_GetResult_Request {
  type RmwMsg = super::action::rmw::ShapeDraw_GetResult_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        goal_id: unique_identifier_msgs::msg::UUID::into_rmw_message(std::borrow::Cow::Owned(msg.goal_id)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        goal_id: unique_identifier_msgs::msg::UUID::into_rmw_message(std::borrow::Cow::Borrowed(&msg.goal_id)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      goal_id: unique_identifier_msgs::msg::UUID::from_rmw_message(msg.goal_id),
    }
  }
}


// Corresponds to action_packages__action__ShapeDraw_GetResult_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ShapeDraw_GetResult_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub status: i8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub result: super::action::ShapeDraw_Result,

}



impl Default for ShapeDraw_GetResult_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::action::rmw::ShapeDraw_GetResult_Response::default())
  }
}

impl rosidl_runtime_rs::Message for ShapeDraw_GetResult_Response {
  type RmwMsg = super::action::rmw::ShapeDraw_GetResult_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        status: msg.status,
        result: super::action::ShapeDraw_Result::into_rmw_message(std::borrow::Cow::Owned(msg.result)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      status: msg.status,
        result: super::action::ShapeDraw_Result::into_rmw_message(std::borrow::Cow::Borrowed(&msg.result)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      status: msg.status,
      result: super::action::ShapeDraw_Result::from_rmw_message(msg.result),
    }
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






#[link(name = "action_packages__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_action_type_support_handle__action_packages__action__ShapeDraw() -> *const std::ffi::c_void;
}

// Corresponds to action_packages__action__ShapeDraw
#[allow(missing_docs, non_camel_case_types)]
pub struct ShapeDraw;

impl rosidl_runtime_rs::Action for ShapeDraw {
  // --- Associated types for client library users ---
  /// The goal message defined in the action definition.
  type Goal = ShapeDraw_Goal;

  /// The result message defined in the action definition.
  type Result = ShapeDraw_Result;

  /// The feedback message defined in the action definition.
  type Feedback = ShapeDraw_Feedback;

  // --- Associated types for client library implementation ---
  /// The feedback message with generic fields which wraps the feedback message.
  type FeedbackMessage = super::action::ShapeDraw_FeedbackMessage;

  /// The send_goal service using a wrapped version of the goal message as a request.
  type SendGoalService = super::action::ShapeDraw_SendGoal;

  /// The generic service to cancel a goal.
  type CancelGoalService = action_msgs::srv::rmw::CancelGoal;

  /// The get_result service using a wrapped version of the result message as a response.
  type GetResultService = super::action::ShapeDraw_GetResult;

  // --- Methods for client library implementation ---
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_action_type_support_handle__action_packages__action__ShapeDraw() }
  }

  fn create_goal_request(
    goal_id: &[u8; 16],
    goal: super::action::rmw::ShapeDraw_Goal,
  ) -> super::action::rmw::ShapeDraw_SendGoal_Request {
   super::action::rmw::ShapeDraw_SendGoal_Request {
      goal_id: unique_identifier_msgs::msg::rmw::UUID { uuid: *goal_id },
      goal,
    }
  }

  fn split_goal_request(
    request: super::action::rmw::ShapeDraw_SendGoal_Request,
  ) -> (
    [u8; 16],
   super::action::rmw::ShapeDraw_Goal,
  ) {
    (request.goal_id.uuid, request.goal)
  }

  fn create_goal_response(
    accepted: bool,
    stamp: (i32, u32),
  ) -> super::action::rmw::ShapeDraw_SendGoal_Response {
   super::action::rmw::ShapeDraw_SendGoal_Response {
      accepted,
      stamp: builtin_interfaces::msg::rmw::Time {
        sec: stamp.0,
        nanosec: stamp.1,
      },
    }
  }

  fn get_goal_response_accepted(
    response: &super::action::rmw::ShapeDraw_SendGoal_Response,
  ) -> bool {
    response.accepted
  }

  fn get_goal_response_stamp(
    response: &super::action::rmw::ShapeDraw_SendGoal_Response,
  ) -> (i32, u32) {
    (response.stamp.sec, response.stamp.nanosec)
  }

  fn create_feedback_message(
    goal_id: &[u8; 16],
    feedback: super::action::rmw::ShapeDraw_Feedback,
  ) -> super::action::rmw::ShapeDraw_FeedbackMessage {
    let mut message = super::action::rmw::ShapeDraw_FeedbackMessage::default();
    message.goal_id.uuid = *goal_id;
    message.feedback = feedback;
    message
  }

  fn split_feedback_message(
    feedback: super::action::rmw::ShapeDraw_FeedbackMessage,
  ) -> (
    [u8; 16],
   super::action::rmw::ShapeDraw_Feedback,
  ) {
    (feedback.goal_id.uuid, feedback.feedback)
  }

  fn create_result_request(
    goal_id: &[u8; 16],
  ) -> super::action::rmw::ShapeDraw_GetResult_Request {
   super::action::rmw::ShapeDraw_GetResult_Request {
      goal_id: unique_identifier_msgs::msg::rmw::UUID { uuid: *goal_id },
    }
  }

  fn get_result_request_uuid(
    request: &super::action::rmw::ShapeDraw_GetResult_Request,
  ) -> &[u8; 16] {
    &request.goal_id.uuid
  }

  fn create_result_response(
    status: i8,
    result: super::action::rmw::ShapeDraw_Result,
  ) -> super::action::rmw::ShapeDraw_GetResult_Response {
   super::action::rmw::ShapeDraw_GetResult_Response {
      status,
      result,
    }
  }

  fn split_result_response(
    response: super::action::rmw::ShapeDraw_GetResult_Response
  ) -> (
    i8,
   super::action::rmw::ShapeDraw_Result,
  ) {
    (response.status, response.result)
  }
}


