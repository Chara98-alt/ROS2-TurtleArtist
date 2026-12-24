#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



// Corresponds to action_packages__msg__TwoInt

// This struct is not documented.
#[allow(missing_docs)]

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::TwoInt::default())
  }
}

impl rosidl_runtime_rs::Message for TwoInt {
  type RmwMsg = super::msg::rmw::TwoInt;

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


