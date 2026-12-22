// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

/// The JiraSettings operations.
pub struct JiraSettingsService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> JiraSettingsService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Returns all application properties or an application property.
    ///
    /// If you specify a value for the `key` parameter, then an application property is returned as an object (not in an array). Otherwise, an array of all editable application properties is returned. See [Set application property](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-application/#api-rest-api-3-application-properties-id-put) for descriptions of editable properties.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_application_property(&self) -> GetApplicationPropertyRequest<'a> {
        GetApplicationPropertyRequest::new(self.client)
    }

    /// Returns the application properties that are accessible on the *Advanced Settings* page. To navigate to the *Advanced Settings* page in Jira, choose the Jira icon > **Jira settings** > **System**, **General Configuration** and then click **Advanced Settings** (in the upper right).
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_advanced_settings(&self) -> GetAdvancedSettingsRequest<'a> {
        GetAdvancedSettingsRequest::new(self.client)
    }

    /// Changes the value of an application property. For example, you can change the value of the `jira.clone.prefix` from its default value of *CLONE -* to *Clone -* if you prefer sentence case capitalization. Editable properties are described below along with their default values.
    ///
    /// #### Advanced settings ####
    ///
    /// The advanced settings below are also accessible in [Jira](https://confluence.atlassian.com/x/vYXKM).
    ///
    /// | Key | Description | Default value |
    /// | -- | -- | -- |
    /// | `jira.clone.prefix` | The string of text prefixed to the title of a cloned issue. | `CLONE -` |
    /// | `jira.date.picker.java.format` | The date format for the Java (server-side) generated dates. This must be the same as the `jira.date.picker.javascript.format` format setting. | `d/MMM/yy` |
    /// | `jira.date.picker.javascript.format` | The date format for the JavaScript (client-side) generated dates. This must be the same as the `jira.date.picker.java.format` format setting. | `%e/%b/%y` |
    /// | `jira.date.time.picker.java.format` | The date format for the Java (server-side) generated date times. This must be the same as the `jira.date.time.picker.javascript.format` format setting. | `dd/MMM/yy h:mm a` |
    /// | `jira.date.time.picker.javascript.format` | The date format for the JavaScript (client-side) generated date times. This must be the same as the `jira.date.time.picker.java.format` format setting. | `%e/%b/%y %I:%M %p` |
    /// | `jira.issue.actions.order` | The default order of actions (such as *Comments* or *Change history*) displayed on the issue view. | `asc` |
    /// | `jira.view.issue.links.sort.order` | The sort order of the list of issue links on the issue view. | `type, status, priority` |
    /// | `jira.comment.collapsing.minimum.hidden` | The minimum number of comments required for comment collapsing to occur. A value of `0` disables comment collapsing. | `4` |
    /// | `jira.newsletter.tip.delay.days` | The number of days before a prompt to sign up to the Jira Insiders newsletter is shown. A value of `-1` disables this feature. | `7` |
    ///
    ///
    /// #### Look and feel ####
    ///
    /// The settings listed below adjust the [look and feel](https://confluence.atlassian.com/x/VwCLLg).
    ///
    /// | Key | Description | Default value |
    /// | -- | -- | -- |
    /// | `jira.lf.date.time` | The [ time format](https://docs.oracle.com/javase/6/docs/api/index.html?java/text/SimpleDateFormat.html). | `h:mm a` |
    /// | `jira.lf.date.day` | The [ day format](https://docs.oracle.com/javase/6/docs/api/index.html?java/text/SimpleDateFormat.html). | `EEEE h:mm a` |
    /// | `jira.lf.date.complete` | The [ date and time format](https://docs.oracle.com/javase/6/docs/api/index.html?java/text/SimpleDateFormat.html). | `dd/MMM/yy h:mm a` |
    /// | `jira.lf.date.dmy` | The [ date format](https://docs.oracle.com/javase/6/docs/api/index.html?java/text/SimpleDateFormat.html). | `dd/MMM/yy` |
    /// | `jira.date.time.picker.use.iso8061` | When enabled, sets Monday as the first day of the week in the date picker, as specified by the ISO8601 standard. | `false` |
    /// | `jira.lf.logo.url` | The URL of the logo image file. | `/images/icon-jira-logo.png` |
    /// | `jira.lf.logo.show.application.title` | Controls the visibility of the application title on the sidebar. | `false` |
    /// | `jira.lf.favicon.url` | The URL of the favicon. | `/favicon.ico` |
    /// | `jira.lf.favicon.hires.url` | The URL of the high-resolution favicon. | `/images/64jira.png` |
    /// | `jira.lf.navigation.bgcolour` | The background color of the sidebar. | `#0747A6` |
    /// | `jira.lf.navigation.highlightcolour` | The color of the text and logo of the sidebar. | `#DEEBFF` |
    /// | `jira.lf.hero.button.base.bg.colour` | The background color of the hero button. | `#3b7fc4` |
    /// | `jira.title` | The text for the application title. The application title can also be set in *General settings*. | `Jira` |
    /// | `jira.option.globalsharing` | Whether filters and dashboards can be shared with anyone signed into Jira. | `true` |
    /// | `xflow.product.suggestions.enabled` | Whether to expose product suggestions for other Atlassian products within Jira. | `true` |
    ///
    ///
    /// #### Other settings ####
    ///
    /// | Key | Description | Default value |
    /// | -- | -- | -- |
    /// | `jira.issuenav.criteria.autoupdate` | Whether instant updates to search criteria is active. | `true` |
    ///
    ///
    /// *Note: Be careful when changing [application properties and advanced settings](https://confluence.atlassian.com/x/vYXKM).*
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn set_application_property(
        &self,
        id: impl Into<String>,
        body: SimpleApplicationProperty,
    ) -> SetApplicationPropertyRequest<'a> {
        SetApplicationPropertyRequest::new(self.client, id, body)
    }

    /// Returns the [global settings](https://confluence.atlassian.com/x/qYXKM) in Jira. These settings determine whether optional features (for example, subtasks, time tracking, and others) are enabled. If time tracking is enabled, this operation also returns the time tracking configuration.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** Permission to access Jira.
    pub fn get_configuration(&self) -> GetConfigurationRequest<'a> {
        GetConfigurationRequest::new(self.client)
    }
}

/// Returns all application properties or an application property.
///
/// If you specify a value for the `key` parameter, then an application property is returned as an object (not in an array). Otherwise, an array of all editable application properties is returned. See [Set application property](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-application/#api-rest-api-3-application-properties-id-put) for descriptions of editable properties.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetApplicationPropertyRequest<'a> {
    client: &'a crate::core::Client,
    key: Option<String>,
    permission_level: Option<String>,
    key_filter: Option<String>,
}

impl<'a> GetApplicationPropertyRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client, key: None, permission_level: None, key_filter: None }
    }

    /// The key of the application property.
    #[must_use]
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());

        self
    }

    /// The permission level of all items being returned in the list.
    #[must_use]
    pub fn permission_level(mut self, value: impl Into<String>) -> Self {
        self.permission_level = Some(value.into());

        self
    }

    /// When a `key` isn't provided, this filters the list of results by the application property `key` using a regular expression. For example, using `jira.lf.*` will return all application properties with keys that start with *jira.lf.*.
    #[must_use]
    pub fn key_filter(mut self, value: impl Into<String>) -> Self {
        self.key_filter = Some(value.into());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/3/application-properties".to_owned());

        if let Some(value) = &self.key {
            config.query.push(("key".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.permission_level {
            config.query.push(("permissionLevel".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.key_filter {
            config.query.push(("keyFilter".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<ApplicationProperty>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetApplicationPropertyRequest, Vec<ApplicationProperty>);

/// Returns the application properties that are accessible on the *Advanced Settings* page. To navigate to the *Advanced Settings* page in Jira, choose the Jira icon > **Jira settings** > **System**, **General Configuration** and then click **Advanced Settings** (in the upper right).
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetAdvancedSettingsRequest<'a> {
    client: &'a crate::core::Client,
}

impl<'a> GetAdvancedSettingsRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            "/rest/api/3/application-properties/advanced-settings".to_owned(),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<ApplicationProperty>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetAdvancedSettingsRequest, Vec<ApplicationProperty>);

/// Changes the value of an application property. For example, you can change the value of the `jira.clone.prefix` from its default value of *CLONE -* to *Clone -* if you prefer sentence case capitalization. Editable properties are described below along with their default values.
///
/// #### Advanced settings ####
///
/// The advanced settings below are also accessible in [Jira](https://confluence.atlassian.com/x/vYXKM).
///
/// | Key | Description | Default value |
/// | -- | -- | -- |
/// | `jira.clone.prefix` | The string of text prefixed to the title of a cloned issue. | `CLONE -` |
/// | `jira.date.picker.java.format` | The date format for the Java (server-side) generated dates. This must be the same as the `jira.date.picker.javascript.format` format setting. | `d/MMM/yy` |
/// | `jira.date.picker.javascript.format` | The date format for the JavaScript (client-side) generated dates. This must be the same as the `jira.date.picker.java.format` format setting. | `%e/%b/%y` |
/// | `jira.date.time.picker.java.format` | The date format for the Java (server-side) generated date times. This must be the same as the `jira.date.time.picker.javascript.format` format setting. | `dd/MMM/yy h:mm a` |
/// | `jira.date.time.picker.javascript.format` | The date format for the JavaScript (client-side) generated date times. This must be the same as the `jira.date.time.picker.java.format` format setting. | `%e/%b/%y %I:%M %p` |
/// | `jira.issue.actions.order` | The default order of actions (such as *Comments* or *Change history*) displayed on the issue view. | `asc` |
/// | `jira.view.issue.links.sort.order` | The sort order of the list of issue links on the issue view. | `type, status, priority` |
/// | `jira.comment.collapsing.minimum.hidden` | The minimum number of comments required for comment collapsing to occur. A value of `0` disables comment collapsing. | `4` |
/// | `jira.newsletter.tip.delay.days` | The number of days before a prompt to sign up to the Jira Insiders newsletter is shown. A value of `-1` disables this feature. | `7` |
///
///
/// #### Look and feel ####
///
/// The settings listed below adjust the [look and feel](https://confluence.atlassian.com/x/VwCLLg).
///
/// | Key | Description | Default value |
/// | -- | -- | -- |
/// | `jira.lf.date.time` | The [ time format](https://docs.oracle.com/javase/6/docs/api/index.html?java/text/SimpleDateFormat.html). | `h:mm a` |
/// | `jira.lf.date.day` | The [ day format](https://docs.oracle.com/javase/6/docs/api/index.html?java/text/SimpleDateFormat.html). | `EEEE h:mm a` |
/// | `jira.lf.date.complete` | The [ date and time format](https://docs.oracle.com/javase/6/docs/api/index.html?java/text/SimpleDateFormat.html). | `dd/MMM/yy h:mm a` |
/// | `jira.lf.date.dmy` | The [ date format](https://docs.oracle.com/javase/6/docs/api/index.html?java/text/SimpleDateFormat.html). | `dd/MMM/yy` |
/// | `jira.date.time.picker.use.iso8061` | When enabled, sets Monday as the first day of the week in the date picker, as specified by the ISO8601 standard. | `false` |
/// | `jira.lf.logo.url` | The URL of the logo image file. | `/images/icon-jira-logo.png` |
/// | `jira.lf.logo.show.application.title` | Controls the visibility of the application title on the sidebar. | `false` |
/// | `jira.lf.favicon.url` | The URL of the favicon. | `/favicon.ico` |
/// | `jira.lf.favicon.hires.url` | The URL of the high-resolution favicon. | `/images/64jira.png` |
/// | `jira.lf.navigation.bgcolour` | The background color of the sidebar. | `#0747A6` |
/// | `jira.lf.navigation.highlightcolour` | The color of the text and logo of the sidebar. | `#DEEBFF` |
/// | `jira.lf.hero.button.base.bg.colour` | The background color of the hero button. | `#3b7fc4` |
/// | `jira.title` | The text for the application title. The application title can also be set in *General settings*. | `Jira` |
/// | `jira.option.globalsharing` | Whether filters and dashboards can be shared with anyone signed into Jira. | `true` |
/// | `xflow.product.suggestions.enabled` | Whether to expose product suggestions for other Atlassian products within Jira. | `true` |
///
///
/// #### Other settings ####
///
/// | Key | Description | Default value |
/// | -- | -- | -- |
/// | `jira.issuenav.criteria.autoupdate` | Whether instant updates to search criteria is active. | `true` |
///
///
/// *Note: Be careful when changing [application properties and advanced settings](https://confluence.atlassian.com/x/vYXKM).*
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct SetApplicationPropertyRequest<'a> {
    client: &'a crate::core::Client,
    id: String,
    body: SimpleApplicationProperty,
}

impl<'a> SetApplicationPropertyRequest<'a> {
    fn new(client: &'a crate::core::Client, id: impl Into<String>, body: SimpleApplicationProperty) -> Self {
        Self { client, id: id.into(), body }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/api/3/application-properties/{}", crate::core::encode_path_segment(&self.id)),
        );

        config.body = Some(crate::core::Body::Json(serde_json::to_value(&self.body)?));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ApplicationProperty> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(SetApplicationPropertyRequest, ApplicationProperty);

/// Returns the [global settings](https://confluence.atlassian.com/x/qYXKM) in Jira. These settings determine whether optional features (for example, subtasks, time tracking, and others) are enabled. If time tracking is enabled, this operation also returns the time tracking configuration.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** Permission to access Jira.
#[derive(Clone)]
pub struct GetConfigurationRequest<'a> {
    client: &'a crate::core::Client,
}

impl<'a> GetConfigurationRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/3/configuration".to_owned());

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Configuration> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetConfigurationRequest, Configuration);
