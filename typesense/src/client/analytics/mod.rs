//! Provides access to the analytics API endpoints for managing rules and posting events.
//!
//! An `Analytics` instance is created via the main `client.analytics()` method.
mod events;
mod rule;
mod rules;
use crate::{Client, Error, execute_wrapper, models};
use events::Events;
use rule::Rule;
use rules::Rules;
use typesense_codegen::apis::analytics_api;

/// Provides methods for interacting with Typesense analytics rules and events.
///
/// This struct is created by calling `client.analytics()`.
pub struct Analytics<'a> {
    pub(super) client: &'a Client,
}

impl<'a> Analytics<'a> {
    /// Creates a new `Analytics` instance.
    #[inline]
    pub(super) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Provides access to endpoints for managing a collection of analytics rules.
    #[inline]
    pub fn rules(&self) -> Rules<'a> {
        Rules::new(self.client)
    }

    /// Provides access to endpoints for managing a single analytics rule.
    ///
    /// # Arguments
    /// * `rule_name` - The name of the analytics rule to manage.
    #[inline]
    pub fn rule(&self, rule_name: &'a str) -> Rule<'a> {
        Rule::new(self.client, rule_name)
    }

    /// Provides access to the endpoint for creating analytics events.
    #[inline]
    pub fn events(&self) -> Events<'a> {
        Events::new(self.client)
    }

    /// Returns the sizes of the in-memory analytics buffers and queues.
    pub async fn status(
        &self,
    ) -> Result<models::AnalyticsStatus, Error<analytics_api::GetAnalyticsStatusError>> {
        execute_wrapper!(self, analytics_api::get_analytics_status)
    }

    /// Triggers a flush of in-memory analytics data to persistent storage.
    pub async fn flush(
        &self,
    ) -> Result<models::AnalyticsEventCreateResponse, Error<analytics_api::FlushAnalyticsError>>
    {
        execute_wrapper!(self, analytics_api::flush_analytics)
    }
}
