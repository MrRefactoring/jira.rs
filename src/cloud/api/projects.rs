// @generated. Do not edit: change the generator or the specification.

use super::super::models::*;

crate::open_enum! {
    /// The default assignee when creating issues for this project.
    pub enum CreateProjectRequest2AssigneeType {
        ProjectLead => "PROJECT_LEAD",
        Unassigned => "UNASSIGNED",
    }
}

crate::open_enum! {
    /// A predefined configuration for a project. The type of the `projectTemplateKey` must match with the type of the `projectTypeKey`.
    pub enum CreateProjectRequest2ProjectTemplateKey {
        ComPyxisGreenhopperJiraGhSimplifiedAgilityKanban => "com.pyxis.greenhopper.jira:gh-simplified-agility-kanban",
        ComPyxisGreenhopperJiraGhSimplifiedAgilityScrum => "com.pyxis.greenhopper.jira:gh-simplified-agility-scrum",
        ComPyxisGreenhopperJiraGhSimplifiedBasic => "com.pyxis.greenhopper.jira:gh-simplified-basic",
        ComPyxisGreenhopperJiraGhSimplifiedKanbanClassic => "com.pyxis.greenhopper.jira:gh-simplified-kanban-classic",
        ComPyxisGreenhopperJiraGhSimplifiedScrumClassic => "com.pyxis.greenhopper.jira:gh-simplified-scrum-classic",
        ComPyxisGreenhopperJiraGhCrossTeamTemplate => "com.pyxis.greenhopper.jira:gh-cross-team-template",
        ComPyxisGreenhopperJiraGhCrossTeamPlanningTemplate => "com.pyxis.greenhopper.jira:gh-cross-team-planning-template",
        ComAtlassianServicedeskSimplifiedItServiceManagement => "com.atlassian.servicedesk:simplified-it-service-management",
        ComAtlassianServicedeskSimplifiedItServiceManagementBasic => "com.atlassian.servicedesk:simplified-it-service-management-basic",
        ComAtlassianServicedeskSimplifiedInternalServiceDesk => "com.atlassian.servicedesk:simplified-internal-service-desk",
        ComAtlassianServicedeskSimplifiedExternalServiceDesk => "com.atlassian.servicedesk:simplified-external-service-desk",
        ComAtlassianServicedeskSimplifiedHrServiceDesk => "com.atlassian.servicedesk:simplified-hr-service-desk",
        ComAtlassianServicedeskSimplifiedFacilitiesServiceDesk => "com.atlassian.servicedesk:simplified-facilities-service-desk",
        ComAtlassianServicedeskSimplifiedLegalServiceDesk => "com.atlassian.servicedesk:simplified-legal-service-desk",
        ComAtlassianServicedeskSimplifiedMarketingServiceDesk => "com.atlassian.servicedesk:simplified-marketing-service-desk",
        ComAtlassianServicedeskSimplifiedFinanceServiceDesk => "com.atlassian.servicedesk:simplified-finance-service-desk",
        ComAtlassianServicedeskSimplifiedAnalyticsServiceDesk => "com.atlassian.servicedesk:simplified-analytics-service-desk",
        ComAtlassianServicedeskSimplifiedDesignServiceDesk => "com.atlassian.servicedesk:simplified-design-service-desk",
        ComAtlassianServicedeskSimplifiedSalesServiceDesk => "com.atlassian.servicedesk:simplified-sales-service-desk",
        ComAtlassianServicedeskSimplifiedHalpServiceDesk => "com.atlassian.servicedesk:simplified-halp-service-desk",
        ComAtlassianServicedeskNextGenItServiceDesk => "com.atlassian.servicedesk:next-gen-it-service-desk",
        ComAtlassianServicedeskNextGenHrServiceDesk => "com.atlassian.servicedesk:next-gen-hr-service-desk",
        ComAtlassianServicedeskNextGenLegalServiceDesk => "com.atlassian.servicedesk:next-gen-legal-service-desk",
        ComAtlassianServicedeskNextGenMarketingServiceDesk => "com.atlassian.servicedesk:next-gen-marketing-service-desk",
        ComAtlassianServicedeskNextGenFacilitiesServiceDesk => "com.atlassian.servicedesk:next-gen-facilities-service-desk",
        ComAtlassianServicedeskNextGenAnalyticsServiceDesk => "com.atlassian.servicedesk:next-gen-analytics-service-desk",
        ComAtlassianServicedeskNextGenFinanceServiceDesk => "com.atlassian.servicedesk:next-gen-finance-service-desk",
        ComAtlassianServicedeskNextGenDesignServiceDesk => "com.atlassian.servicedesk:next-gen-design-service-desk",
        ComAtlassianServicedeskNextGenSalesServiceDesk => "com.atlassian.servicedesk:next-gen-sales-service-desk",
        ComAtlassianServicedeskCompanyManagedBlankServiceProject => "com.atlassian.servicedesk:company-managed-blank-service-project",
        ComAtlassianServicedeskCompanyManagedGeneralServiceProject => "com.atlassian.servicedesk:company-managed-general-service-project",
        ComAtlassianServicedeskTeamManagedGeneralServiceProject => "com.atlassian.servicedesk:team-managed-general-service-project",
        ComAtlassianJiraCoreProjectTemplatesJiraCoreSimplifiedContentManagement => "com.atlassian.jira-core-project-templates:jira-core-simplified-content-management",
        ComAtlassianJiraCoreProjectTemplatesJiraCoreSimplifiedDocumentApproval => "com.atlassian.jira-core-project-templates:jira-core-simplified-document-approval",
        ComAtlassianJiraCoreProjectTemplatesJiraCoreSimplifiedLeadTracking => "com.atlassian.jira-core-project-templates:jira-core-simplified-lead-tracking",
        ComAtlassianJiraCoreProjectTemplatesJiraCoreSimplifiedProcessControl => "com.atlassian.jira-core-project-templates:jira-core-simplified-process-control",
        ComAtlassianJiraCoreProjectTemplatesJiraCoreSimplifiedProcurement => "com.atlassian.jira-core-project-templates:jira-core-simplified-procurement",
        ComAtlassianJiraCoreProjectTemplatesJiraCoreSimplifiedProjectManagement => "com.atlassian.jira-core-project-templates:jira-core-simplified-project-management",
        ComAtlassianJiraCoreProjectTemplatesJiraCoreSimplifiedRecruitment => "com.atlassian.jira-core-project-templates:jira-core-simplified-recruitment",
        ComAtlassianJiraCoreProjectTemplatesJiraCoreSimplifiedTask => "com.atlassian.jira-core-project-templates:jira-core-simplified-task-",
        ComAtlassianJcsCustomerServiceManagement => "com.atlassian.jcs:customer-service-management",
    }
}

crate::open_enum! {
    /// The [project type](https://confluence.atlassian.com/x/GwiiLQ#Jiraapplicationsoverview-Productfeaturesandprojecttypes), which defines the application-specific feature set. If you don't specify the project template you have to specify the project type.
    pub enum CreateProjectRequest2ProjectTypeKey {
        Software => "software",
        ServiceDesk => "service_desk",
        Business => "business",
        CustomerService => "customer_service",
        ProductDiscovery => "product_discovery",
    }
}

crate::open_enum! {
    pub enum GetRecentRequestExpandValue {
        Description => "description",
        ProjectKeys => "projectKeys",
        Lead => "lead",
        IssueTypes => "issueTypes",
        Url => "url",
        Permissions => "permissions",
        Insight => "insight",
        Value => "*",
    }
}

crate::open_enum! {
    /// [Order](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#ordering) the results by a field.
    ///
    ///  *  `category` Sorts by project category. A complete list of category IDs is found using [Get all project categories](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-project-category/#api-rest-api-3-projectCategory-get).
    ///  *  `issueCount` Sorts by the total number of issues in each project.
    ///  *  `key` Sorts by project key.
    ///  *  `lastIssueUpdatedTime` Sorts by the last issue update time.
    ///  *  `name` Sorts by project name.
    ///  *  `owner` Sorts by project lead.
    ///  *  `archivedDate` EXPERIMENTAL. Sorts by project archived date.
    ///  *  `deletedDate` EXPERIMENTAL. Sorts by project deleted date.
    pub enum SearchProjectsRequestOrderBy {
        Category => "category",
        CategoryDescending => "-category",
        CategoryAscending => "+category",
        Key => "key",
        KeyDescending => "-key",
        KeyAscending => "+key",
        Name => "name",
        NameDescending => "-name",
        NameAscending => "+name",
        Owner => "owner",
        OwnerDescending => "-owner",
        OwnerAscending => "+owner",
        IssueCount => "issueCount",
        IssueCountDescending => "-issueCount",
        IssueCountAscending => "+issueCount",
        LastIssueUpdatedDate => "lastIssueUpdatedDate",
        LastIssueUpdatedDateDescending => "-lastIssueUpdatedDate",
        LastIssueUpdatedDateAscending => "+lastIssueUpdatedDate",
        ArchivedDate => "archivedDate",
        ArchivedDateAscending => "+archivedDate",
        ArchivedDateDescending => "-archivedDate",
        DeletedDate => "deletedDate",
        DeletedDateAscending => "+deletedDate",
        DeletedDateDescending => "-deletedDate",
    }
}

crate::open_enum! {
    /// Filter results by projects for which the user can:
    ///
    ///  *  `view` the project, meaning that they have one of the following permissions:
    ///
    ///      *  *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///      *  *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///      *  *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    ///  *  `browse` the project, meaning that they have the *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///  *  `edit` the project, meaning that they have one of the following permissions:
    ///
    ///      *  *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///      *  *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    ///  *  `create` the project, meaning that they have the *Create issues* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project in which the issue is created.
    pub enum SearchProjectsRequestAction {
        View => "view",
        Browse => "browse",
        Edit => "edit",
        Create => "create",
    }
}

crate::open_enum! {
    pub enum SearchProjectsRequestExpandValue {
        Description => "description",
        ProjectKeys => "projectKeys",
        Lead => "lead",
        IssueTypes => "issueTypes",
        Url => "url",
        Insight => "insight",
    }
}

crate::open_enum! {
    pub enum SearchProjectsRequestStatus {
        Live => "live",
        Archived => "archived",
        Deleted => "deleted",
    }
}

crate::open_enum! {
    pub enum GetProjectRequestExpandValue {
        Description => "description",
        IssueTypes => "issueTypes",
        Lead => "lead",
        ProjectKeys => "projectKeys",
        IssueTypeHierarchy => "issueTypeHierarchy",
    }
}

crate::open_enum! {
    pub enum UpdateProjectRequestExpandValue {
        Description => "description",
        IssueTypes => "issueTypes",
        Lead => "lead",
        ProjectKeys => "projectKeys",
    }
}

crate::open_enum! {
    pub enum GetNotificationSchemeForProjectRequestExpandValue {
        All => "all",
        Field => "field",
        Group => "group",
        NotificationSchemeEvents => "notificationSchemeEvents",
        ProjectRole => "projectRole",
        User => "user",
    }
}

/// The Projects operations.
pub struct ProjectsService<'a> {
    client: &'a crate::core::Client,
}

impl<'a> ProjectsService<'a> {
    pub(crate) fn new(client: &'a crate::core::Client) -> Self {
        Self { client }
    }

    /// Creates a project based on a project type template, as shown in the following table:
    ///
    /// | Project Type Key | Project Template Key |
    /// |--|--|
    /// | `business` | `com.atlassian.jira-core-project-templates:jira-core-simplified-content-management`, `com.atlassian.jira-core-project-templates:jira-core-simplified-document-approval`, `com.atlassian.jira-core-project-templates:jira-core-simplified-lead-tracking`, `com.atlassian.jira-core-project-templates:jira-core-simplified-process-control`, `com.atlassian.jira-core-project-templates:jira-core-simplified-procurement`, `com.atlassian.jira-core-project-templates:jira-core-simplified-project-management`, `com.atlassian.jira-core-project-templates:jira-core-simplified-recruitment`, `com.atlassian.jira-core-project-templates:jira-core-simplified-task-tracking` |
    /// | `service_desk` | `com.atlassian.servicedesk:simplified-it-service-management`, `com.atlassian.servicedesk:simplified-external-service-desk`, `com.atlassian.servicedesk:simplified-hr-service-desk`, `com.atlassian.servicedesk:simplified-facilities-service-desk`, `com.atlassian.servicedesk:simplified-legal-service-desk`, `com.atlassian.servicedesk:simplified-analytics-service-desk`, `com.atlassian.servicedesk:simplified-marketing-service-desk`, `com.atlassian.servicedesk:simplified-design-service-desk`, `com.atlassian.servicedesk:simplified-sales-service-desk`, `com.atlassian.servicedesk:simplified-finance-service-desk`, `com.atlassian.servicedesk:company-managed-blank-service-project`, `com.atlassian.servicedesk:company-managed-general-service-project`, `com.atlassian.servicedesk:team-managed-general-service-project`, `com.atlassian.servicedesk:next-gen-it-service-desk`, `com.atlassian.servicedesk:next-gen-hr-service-desk`, `com.atlassian.servicedesk:next-gen-legal-service-desk`, `com.atlassian.servicedesk:next-gen-marketing-service-desk`, `com.atlassian.servicedesk:next-gen-facilities-service-desk`, `com.atlassian.servicedesk:next-gen-analytics-service-desk`, `com.atlassian.servicedesk:next-gen-finance-service-desk`, `com.atlassian.servicedesk:next-gen-design-service-desk`, `com.atlassian.servicedesk:next-gen-sales-service-desk` |
    /// | `software` | `com.pyxis.greenhopper.jira:gh-simplified-agility-kanban`, `com.pyxis.greenhopper.jira:gh-simplified-agility-scrum`, `com.pyxis.greenhopper.jira:gh-simplified-basic`, `com.pyxis.greenhopper.jira:gh-simplified-kanban-classic`, `com.pyxis.greenhopper.jira:gh-simplified-scrum-classic` |
    /// | `customer_service` | `com.atlassian.jcs:customer-service-management` |
    /// The project types are available according to the installed Jira features as follows:
    ///
    ///  *  Jira Core, the default, enables `business` projects.
    ///  *  Jira Service Management enables `service_desk` projects.
    ///  *  Jira Software enables `software` projects.
    ///  *  Jira Customer Service enables `customer_service` projects.
    ///
    /// To determine which features are installed, go to **Jira settings** > **Apps** > **Manage apps** and review the System Apps list. To add Jira Software or Jira Service Management into a JIRA instance, use **Jira settings** > **Apps** > **Finding new apps**. For more information, see [ Managing add-ons](https://confluence.atlassian.com/x/S31NLg).
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn create_project(
        &self,
        key: impl Into<String>,
        lead_account_id: impl Into<String>,
        name: impl Into<String>,
    ) -> ProjectsCreateProjectRequest<'a> {
        ProjectsCreateProjectRequest::new(self.client, key, lead_account_id, name)
    }

    /// **Experimental.** Returns a list of up to 20 projects recently viewed by the user that are still visible to the user.
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** Projects are returned only where the user has one of:
    ///
    ///  *  *Browse Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///  *  *Administer Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///  *  *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn get_recent(&self) -> GetRecentRequest<'a> {
        GetRecentRequest::new(self.client)
    }

    /// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of projects visible to the user.
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** Projects are returned only where the user has one of:
    ///
    ///  *  *Browse Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///  *  *Administer Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///  *  *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn search_projects(&self) -> SearchProjectsRequest<'a> {
        SearchProjectsRequest::new(self.client)
    }

    /// Returns the [project details](https://confluence.atlassian.com/x/ahLpNw) for a project.
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    pub fn get_project(&self, project_id_or_key: impl Into<String>) -> GetProjectRequest<'a> {
        GetProjectRequest::new(self.client, project_id_or_key)
    }

    /// Updates the [project details](https://confluence.atlassian.com/x/ahLpNw) of a project.
    ///
    /// All parameters are optional in the body of the request. Schemes will only be updated if they are included in the request, any omitted schemes will be left unchanged.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg). is only needed when changing the schemes or project key. Otherwise you will only need *Administer Projects* [project permission](https://confluence.atlassian.com/x/yodKLg)
    pub fn update_project(
        &self,
        project_id_or_key: impl Into<String>,
        update_project_details: UpdateProjectDetails,
    ) -> UpdateProjectRequest<'a> {
        UpdateProjectRequest::new(self.client, project_id_or_key, update_project_details)
    }

    /// Deletes a project.
    ///
    /// You can't delete a project if it's archived. To delete an archived project, restore the project and then delete it. To restore a project, use the Jira UI.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn delete_project(&self, project_id_or_key: impl Into<String>) -> DeleteProjectRequest<'a> {
        DeleteProjectRequest::new(self.client, project_id_or_key)
    }

    /// Archives a project. You can't delete a project if it's archived. To delete an archived project, restore the project and then delete it. To restore a project, use the Jira UI.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn archive_project(&self, project_id_or_key: impl Into<String>) -> ArchiveProjectRequest<'a> {
        ArchiveProjectRequest::new(self.client, project_id_or_key)
    }

    /// **Experimental.** Deletes a project asynchronously.
    ///
    /// This operation is:
    ///
    ///  *  transactional, that is, if part of the delete fails the project is not deleted.
    ///  *  [asynchronous](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#async). Follow the `location` link in the response to determine the status of the task and use [Get task](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-task/#api-rest-api-3-task-taskId-get) to obtain subsequent updates.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    pub fn delete_project_asynchronously(
        &self,
        project_id_or_key: impl Into<String>,
    ) -> DeleteProjectAsynchronouslyRequest<'a> {
        DeleteProjectAsynchronouslyRequest::new(self.client, project_id_or_key)
    }

    /// **Experimental.** Restores a project that has been archived or placed in the Jira recycle bin.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
    ///
    ///  *  *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg)for Company managed projects.
    ///  *  *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg) or *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project for Team managed projects.
    pub fn restore(&self, project_id_or_key: impl Into<String>) -> RestoreRequest<'a> {
        RestoreRequest::new(self.client, project_id_or_key)
    }

    /// Returns the valid statuses for a project. The statuses are grouped by issue type, as each project has a set of valid issue types and each issue type has a set of valid statuses.
    ///
    /// This operation can be accessed anonymously.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Browse Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    pub fn get_all_statuses(&self, project_id_or_key: impl Into<String>) -> GetAllStatusesRequest<'a> {
        GetAllStatusesRequest::new(self.client, project_id_or_key)
    }

    /// Get the issue type hierarchy for a next-gen project.
    ///
    /// The issue type hierarchy for a project consists of:
    ///
    ///  *  *Epic* at level 1 (optional).
    ///  *  One or more issue types at level 0 such as *Story*, *Task*, or *Bug*. Where the issue type *Epic* is defined, these issue types are used to break down the content of an epic.
    ///  *  *Subtask* at level -1 (optional). This issue type enables level 0 issue types to be broken down into components. Issues based on a level -1 issue type must have a parent issue.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    pub fn get_hierarchy(&self, project_id: i64) -> GetHierarchyRequest<'a> {
        GetHierarchyRequest::new(self.client, project_id)
    }

    /// Gets a [notification scheme](https://confluence.atlassian.com/x/8YdKLg) associated with the project.
    ///
    /// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg) or *Administer Projects* [project permission](https://confluence.atlassian.com/x/yodKLg).
    pub fn get_notification_scheme_for_project(
        &self,
        project_key_or_id: impl Into<String>,
    ) -> GetNotificationSchemeForProjectRequest<'a> {
        GetNotificationSchemeForProjectRequest::new(self.client, project_key_or_id)
    }
}

/// Creates a project based on a project type template, as shown in the following table:
///
/// | Project Type Key | Project Template Key |
/// |--|--|
/// | `business` | `com.atlassian.jira-core-project-templates:jira-core-simplified-content-management`, `com.atlassian.jira-core-project-templates:jira-core-simplified-document-approval`, `com.atlassian.jira-core-project-templates:jira-core-simplified-lead-tracking`, `com.atlassian.jira-core-project-templates:jira-core-simplified-process-control`, `com.atlassian.jira-core-project-templates:jira-core-simplified-procurement`, `com.atlassian.jira-core-project-templates:jira-core-simplified-project-management`, `com.atlassian.jira-core-project-templates:jira-core-simplified-recruitment`, `com.atlassian.jira-core-project-templates:jira-core-simplified-task-tracking` |
/// | `service_desk` | `com.atlassian.servicedesk:simplified-it-service-management`, `com.atlassian.servicedesk:simplified-external-service-desk`, `com.atlassian.servicedesk:simplified-hr-service-desk`, `com.atlassian.servicedesk:simplified-facilities-service-desk`, `com.atlassian.servicedesk:simplified-legal-service-desk`, `com.atlassian.servicedesk:simplified-analytics-service-desk`, `com.atlassian.servicedesk:simplified-marketing-service-desk`, `com.atlassian.servicedesk:simplified-design-service-desk`, `com.atlassian.servicedesk:simplified-sales-service-desk`, `com.atlassian.servicedesk:simplified-finance-service-desk`, `com.atlassian.servicedesk:company-managed-blank-service-project`, `com.atlassian.servicedesk:company-managed-general-service-project`, `com.atlassian.servicedesk:team-managed-general-service-project`, `com.atlassian.servicedesk:next-gen-it-service-desk`, `com.atlassian.servicedesk:next-gen-hr-service-desk`, `com.atlassian.servicedesk:next-gen-legal-service-desk`, `com.atlassian.servicedesk:next-gen-marketing-service-desk`, `com.atlassian.servicedesk:next-gen-facilities-service-desk`, `com.atlassian.servicedesk:next-gen-analytics-service-desk`, `com.atlassian.servicedesk:next-gen-finance-service-desk`, `com.atlassian.servicedesk:next-gen-design-service-desk`, `com.atlassian.servicedesk:next-gen-sales-service-desk` |
/// | `software` | `com.pyxis.greenhopper.jira:gh-simplified-agility-kanban`, `com.pyxis.greenhopper.jira:gh-simplified-agility-scrum`, `com.pyxis.greenhopper.jira:gh-simplified-basic`, `com.pyxis.greenhopper.jira:gh-simplified-kanban-classic`, `com.pyxis.greenhopper.jira:gh-simplified-scrum-classic` |
/// | `customer_service` | `com.atlassian.jcs:customer-service-management` |
/// The project types are available according to the installed Jira features as follows:
///
///  *  Jira Core, the default, enables `business` projects.
///  *  Jira Service Management enables `service_desk` projects.
///  *  Jira Software enables `software` projects.
///  *  Jira Customer Service enables `customer_service` projects.
///
/// To determine which features are installed, go to **Jira settings** > **Apps** > **Manage apps** and review the System Apps list. To add Jira Software or Jira Service Management into a JIRA instance, use **Jira settings** > **Apps** > **Finding new apps**. For more information, see [ Managing add-ons](https://confluence.atlassian.com/x/S31NLg).
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct ProjectsCreateProjectRequest<'a> {
    client: &'a crate::core::Client,
    assignee_type: Option<CreateProjectRequest2AssigneeType>,
    avatar_id: Option<i64>,
    category_id: Option<i64>,
    description: Option<String>,
    field_scheme: Option<i64>,
    issue_security_scheme: Option<i64>,
    issue_type_scheme: Option<i64>,
    issue_type_screen_scheme: Option<i64>,
    key: String,
    lead_account_id: String,
    name: String,
    notification_scheme: Option<i64>,
    permission_scheme: Option<i64>,
    project_template_key: Option<CreateProjectRequest2ProjectTemplateKey>,
    project_type_key: Option<CreateProjectRequest2ProjectTypeKey>,
    url: Option<String>,
    workflow_scheme: Option<i64>,
}

impl<'a> ProjectsCreateProjectRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        key: impl Into<String>,
        lead_account_id: impl Into<String>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            client,
            key: key.into(),
            lead_account_id: lead_account_id.into(),
            name: name.into(),
            assignee_type: None,
            avatar_id: None,
            category_id: None,
            description: None,
            field_scheme: None,
            issue_security_scheme: None,
            issue_type_scheme: None,
            issue_type_screen_scheme: None,
            notification_scheme: None,
            permission_scheme: None,
            project_template_key: None,
            project_type_key: None,
            url: None,
            workflow_scheme: None,
        }
    }

    /// The default assignee when creating issues for this project.
    #[must_use]
    pub fn assignee_type(mut self, value: impl Into<CreateProjectRequest2AssigneeType>) -> Self {
        self.assignee_type = Some(value.into());

        self
    }

    /// An integer value for the project's avatar.
    #[must_use]
    pub fn avatar_id(mut self, value: i64) -> Self {
        self.avatar_id = Some(value);

        self
    }

    /// The ID of the project's category. A complete list of category IDs is found using the [Get all project categories](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-project-category/#api-rest-api-3-projectCategory-get) operation.
    #[must_use]
    pub fn category_id(mut self, value: i64) -> Self {
        self.category_id = Some(value);

        self
    }

    /// A brief description of the project.
    #[must_use]
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());

        self
    }

    /// The ID of the field scheme for the project. Use the [Get field schemes](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-config/#api-rest-api-3-config-fieldschemes-get) operation to get a list of field scheme IDs. If you specify the field scheme you cannot specify the project template key.
    #[must_use]
    pub fn field_scheme(mut self, value: i64) -> Self {
        self.field_scheme = Some(value);

        self
    }

    /// The ID of the issue security scheme for the project, which enables you to control who can and cannot view issues. Use the [Get issue security schemes](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-issue-security-schemes/#api-rest-api-3-issuesecurityschemes-get) resource to get all issue security scheme IDs.
    #[must_use]
    pub fn issue_security_scheme(mut self, value: i64) -> Self {
        self.issue_security_scheme = Some(value);

        self
    }

    /// The ID of the issue type scheme for the project. Use the [Get all issue type schemes](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-issue-type-schemes/#api-rest-api-3-issuetypescheme-get) operation to get a list of issue type scheme IDs. If you specify the issue type scheme you cannot specify the project template key.
    #[must_use]
    pub fn issue_type_scheme(mut self, value: i64) -> Self {
        self.issue_type_scheme = Some(value);

        self
    }

    /// The ID of the issue type screen scheme for the project. Use the [Get all issue type screen schemes](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-issue-type-screen-schemes/#api-rest-api-3-issuetypescreenscheme-get) operation to get a list of issue type screen scheme IDs. If you specify the issue type screen scheme you cannot specify the project template key.
    #[must_use]
    pub fn issue_type_screen_scheme(mut self, value: i64) -> Self {
        self.issue_type_screen_scheme = Some(value);

        self
    }

    /// The ID of the notification scheme for the project. Use the [Get notification schemes](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-notification-schemes/#api-rest-api-3-notificationscheme-get) resource to get a list of notification scheme IDs.
    #[must_use]
    pub fn notification_scheme(mut self, value: i64) -> Self {
        self.notification_scheme = Some(value);

        self
    }

    /// The ID of the permission scheme for the project. Use the [Get all permission schemes](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-permission-schemes/#api-rest-api-3-permissionscheme-get) resource to see a list of all permission scheme IDs.
    #[must_use]
    pub fn permission_scheme(mut self, value: i64) -> Self {
        self.permission_scheme = Some(value);

        self
    }

    /// A predefined configuration for a project. The type of the `projectTemplateKey` must match with the type of the `projectTypeKey`.
    #[must_use]
    pub fn project_template_key(mut self, value: impl Into<CreateProjectRequest2ProjectTemplateKey>) -> Self {
        self.project_template_key = Some(value.into());

        self
    }

    /// The [project type](https://confluence.atlassian.com/x/GwiiLQ#Jiraapplicationsoverview-Productfeaturesandprojecttypes), which defines the application-specific feature set. If you don't specify the project template you have to specify the project type.
    #[must_use]
    pub fn project_type_key(mut self, value: impl Into<CreateProjectRequest2ProjectTypeKey>) -> Self {
        self.project_type_key = Some(value.into());

        self
    }

    /// A link to information about this project, such as project documentation
    #[must_use]
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());

        self
    }

    /// The ID of the workflow scheme for the project. Use the [Get all workflow schemes](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-workflow-schemes/#api-rest-api-3-workflowscheme-get) operation to get a list of workflow scheme IDs. If you specify the workflow scheme you cannot specify the project template key.
    #[must_use]
    pub fn workflow_scheme(mut self, value: i64) -> Self {
        self.workflow_scheme = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(crate::core::Method::POST, "/rest/api/3/project".to_owned());

        let mut body = serde_json::Map::new();

        if let Some(value) = &self.assignee_type {
            body.insert("assigneeType".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.avatar_id {
            body.insert("avatarId".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.category_id {
            body.insert("categoryId".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.description {
            body.insert("description".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.field_scheme {
            body.insert("fieldScheme".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.issue_security_scheme {
            body.insert("issueSecurityScheme".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.issue_type_scheme {
            body.insert("issueTypeScheme".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.issue_type_screen_scheme {
            body.insert("issueTypeScreenScheme".to_owned(), serde_json::to_value(value)?);
        }

        body.insert("key".to_owned(), serde_json::to_value(&self.key)?);

        body.insert("leadAccountId".to_owned(), serde_json::to_value(&self.lead_account_id)?);

        body.insert("name".to_owned(), serde_json::to_value(&self.name)?);

        if let Some(value) = &self.notification_scheme {
            body.insert("notificationScheme".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.permission_scheme {
            body.insert("permissionScheme".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.project_template_key {
            body.insert("projectTemplateKey".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.project_type_key {
            body.insert("projectTypeKey".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.url {
            body.insert("url".to_owned(), serde_json::to_value(value)?);
        }

        if let Some(value) = &self.workflow_scheme {
            body.insert("workflowScheme".to_owned(), serde_json::to_value(value)?);
        }

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ProjectIdentifiers> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(ProjectsCreateProjectRequest, ProjectIdentifiers);

/// **Experimental.** Returns a list of up to 20 projects recently viewed by the user that are still visible to the user.
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** Projects are returned only where the user has one of:
///
///  *  *Browse Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
///  *  *Administer Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
///  *  *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct GetRecentRequest<'a> {
    client: &'a crate::core::Client,
    expand: Option<Vec<GetRecentRequestExpandValue>>,
    properties: Option<Vec<StringList>>,
}

impl<'a> GetRecentRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self { client, expand: None, properties: None }
    }

    /// Use [expand](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#expansion) to include additional information in the response. This parameter accepts a comma-separated list. Expanded options include:
    ///
    ///  *  `description` Returns the project description.
    ///  *  `projectKeys` Returns all project keys associated with a project.
    ///  *  `lead` Returns information about the project lead.
    ///  *  `issueTypes` Returns all issue types associated with the project.
    ///  *  `url` Returns the URL associated with the project.
    ///  *  `permissions` Returns the permissions associated with the project.
    ///  *  `insight` EXPERIMENTAL. Returns the insight details of total issue count and last issue update time for the project.
    ///  *  `*` Returns the project with all available expand options.
    #[must_use]
    pub fn expand(mut self, value: impl IntoIterator<Item = impl Into<GetRecentRequestExpandValue>>) -> Self {
        self.expand = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// **Experimental.** EXPERIMENTAL. A list of project properties to return for the project. This parameter accepts a comma-separated list. Invalid property names are ignored.
    #[must_use]
    pub fn properties(mut self, value: impl IntoIterator<Item = StringList>) -> Self {
        self.properties = Some(value.into_iter().collect());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/3/project/recent".to_owned());

        if let Some(value) = &self.expand {
            config.query.push((
                "expand".to_owned(),
                crate::core::QueryValue::Scalar(value.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")),
            ));
        }

        if let Some(value) = &self.properties {
            config.query.push(("properties".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<Project>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetRecentRequest, Vec<Project>);

/// Returns a [paginated](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#pagination) list of projects visible to the user.
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** Projects are returned only where the user has one of:
///
///  *  *Browse Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
///  *  *Administer Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
///  *  *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct SearchProjectsRequest<'a> {
    client: &'a crate::core::Client,
    start_at: Option<i64>,
    max_results: Option<i64>,
    order_by: Option<SearchProjectsRequestOrderBy>,
    id: Option<Vec<i64>>,
    keys: Option<Vec<String>>,
    query: Option<String>,
    type_key: Option<Vec<String>>,
    category_id: Option<i64>,
    action: Option<SearchProjectsRequestAction>,
    expand: Option<Vec<SearchProjectsRequestExpandValue>>,
    status: Option<Vec<SearchProjectsRequestStatus>>,
    properties: Option<Vec<StringList>>,
    property_query: Option<String>,
    nulls_last: Option<bool>,
}

impl<'a> SearchProjectsRequest<'a> {
    fn new(client: &'a crate::core::Client) -> Self {
        Self {
            client,
            start_at: None,
            max_results: None,
            order_by: None,
            id: None,
            keys: None,
            query: None,
            type_key: None,
            category_id: None,
            action: None,
            expand: None,
            status: None,
            properties: None,
            property_query: None,
            nulls_last: None,
        }
    }

    /// The index of the first item to return in a page of results (page offset).
    #[must_use]
    pub fn start_at(mut self, value: i64) -> Self {
        self.start_at = Some(value);

        self
    }

    /// The maximum number of items to return per page. Must be less than or equal to 100. If a value greater than 100 is provided, the `maxResults` parameter will default to 100.
    #[must_use]
    pub fn max_results(mut self, value: i64) -> Self {
        self.max_results = Some(value);

        self
    }

    /// [Order](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#ordering) the results by a field.
    ///
    ///  *  `category` Sorts by project category. A complete list of category IDs is found using [Get all project categories](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-project-category/#api-rest-api-3-projectCategory-get).
    ///  *  `issueCount` Sorts by the total number of issues in each project.
    ///  *  `key` Sorts by project key.
    ///  *  `lastIssueUpdatedTime` Sorts by the last issue update time.
    ///  *  `name` Sorts by project name.
    ///  *  `owner` Sorts by project lead.
    ///  *  `archivedDate` EXPERIMENTAL. Sorts by project archived date.
    ///  *  `deletedDate` EXPERIMENTAL. Sorts by project deleted date.
    #[must_use]
    pub fn order_by(mut self, value: impl Into<SearchProjectsRequestOrderBy>) -> Self {
        self.order_by = Some(value.into());

        self
    }

    /// The project IDs to filter the results by. To include multiple IDs, provide an ampersand-separated list. For example, `id=10000&id=10001`. Up to 50 project IDs can be provided.
    #[must_use]
    pub fn id(mut self, value: impl IntoIterator<Item = i64>) -> Self {
        self.id = Some(value.into_iter().collect());

        self
    }

    /// The project keys to filter the results by. To include multiple keys, provide an ampersand-separated list. For example, `keys=PA&keys=PB`. Up to 50 project keys can be provided.
    #[must_use]
    pub fn keys(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.keys = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// Filter the results using a literal string. Projects with a matching `key` or `name` are returned (case insensitive).
    #[must_use]
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());

        self
    }

    /// Orders results by the [project type](https://confluence.atlassian.com/x/GwiiLQ#Jiraapplicationsoverview-Productfeaturesandprojecttypes). This parameter accepts a comma-separated list. Valid values are `business`, `service_desk`, and `software`.
    #[must_use]
    pub fn type_key(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.type_key = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The ID of the project's category. A complete list of category IDs is found using the [Get all project categories](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-project-category/#api-rest-api-3-projectCategory-get) operation.
    #[must_use]
    pub fn category_id(mut self, value: i64) -> Self {
        self.category_id = Some(value);

        self
    }

    /// Filter results by projects for which the user can:
    ///
    ///  *  `view` the project, meaning that they have one of the following permissions:
    ///
    ///      *  *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///      *  *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///      *  *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    ///  *  `browse` the project, meaning that they have the *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///  *  `edit` the project, meaning that they have one of the following permissions:
    ///
    ///      *  *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
    ///      *  *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
    ///  *  `create` the project, meaning that they have the *Create issues* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project in which the issue is created.
    #[must_use]
    pub fn action(mut self, value: impl Into<SearchProjectsRequestAction>) -> Self {
        self.action = Some(value.into());

        self
    }

    /// Use [expand](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#expansion) to include additional information in the response. This parameter accepts a comma-separated list. Expanded options include:
    ///
    ///  *  `description` Returns the project description.
    ///  *  `projectKeys` Returns all project keys associated with a project.
    ///  *  `lead` Returns information about the project lead.
    ///  *  `issueTypes` Returns all issue types associated with the project.
    ///  *  `url` Returns the URL associated with the project.
    ///  *  `insight` EXPERIMENTAL. Returns the insight details of total issue count and last issue update time for the project.
    #[must_use]
    pub fn expand(mut self, value: impl IntoIterator<Item = impl Into<SearchProjectsRequestExpandValue>>) -> Self {
        self.expand = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// **Experimental.** EXPERIMENTAL. Filter results by project status:
    ///
    ///  *  `live` Search live projects.
    ///  *  `archived` Search archived projects.
    ///  *  `deleted` Search deleted projects, those in the recycle bin.
    #[must_use]
    pub fn status(mut self, value: impl IntoIterator<Item = impl Into<SearchProjectsRequestStatus>>) -> Self {
        self.status = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// A list of project properties to return for the project. This parameter accepts a comma-separated list.
    #[must_use]
    pub fn properties(mut self, value: impl IntoIterator<Item = StringList>) -> Self {
        self.properties = Some(value.into_iter().collect());

        self
    }

    /// A query string used to search properties. The query string cannot be specified using a JSON object. For example, to search for the value of `nested` from `{"something":{"nested":1,"other":2}}` use `[thepropertykey].something.nested=1`. Note that the propertyQuery key is enclosed in square brackets to enable searching where the propertyQuery key includes dot (.) or equals (=) characters. Note that `thepropertykey` is only returned when included in `properties`.
    #[must_use]
    pub fn property_query(mut self, value: impl Into<String>) -> Self {
        self.property_query = Some(value.into());

        self
    }

    /// **Experimental.** EXPERIMENTAL. When true, projects without an issue update are sorted last when ordering by `lastIssueUpdatedTime`, in either direction. Ignored for other `orderBy` fields. Requires `expand=insight`, otherwise no project has issue update data to sort by.
    #[must_use]
    pub fn nulls_last(mut self, value: bool) -> Self {
        self.nulls_last = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config =
            crate::core::RequestConfig::new(crate::core::Method::GET, "/rest/api/3/project/search".to_owned());

        if let Some(value) = &self.start_at {
            config.query.push(("startAt".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.max_results {
            config.query.push(("maxResults".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.order_by {
            config.query.push(("orderBy".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        if let Some(value) = &self.id {
            config.query.push(("id".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        if let Some(value) = &self.keys {
            config.query.push(("keys".to_owned(), crate::core::QueryValue::List(value.clone())));
        }

        if let Some(value) = &self.query {
            config.query.push(("query".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.type_key {
            config.query.push(("typeKey".to_owned(), crate::core::QueryValue::Scalar(value.join(","))));
        }

        if let Some(value) = &self.category_id {
            config.query.push(("categoryId".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        if let Some(value) = &self.action {
            config.query.push(("action".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        if let Some(value) = &self.expand {
            config.query.push((
                "expand".to_owned(),
                crate::core::QueryValue::Scalar(value.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")),
            ));
        }

        if let Some(value) = &self.status {
            config.query.push(("status".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        if let Some(value) = &self.properties {
            config.query.push(("properties".to_owned(), crate::core::QueryValue::from_serializable(value)?));
        }

        if let Some(value) = &self.property_query {
            config.query.push(("propertyQuery".to_owned(), crate::core::QueryValue::Scalar(value.clone())));
        }

        if let Some(value) = &self.nulls_last {
            config.query.push(("nullsLast".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        Ok(config)
    }

    /// Every item the request matches, one page fetched at a time.
    ///
    /// The first page uses this request; later pages advance the offset. The stream ends at the last page,
    /// a known total, or an empty page.
    /// The stream also ends without an error at an empty page even if `total` promised more, since the
    /// listing can change while it is read.
    /// Reading it needs `TryStreamExt`,
    /// re-exported as [`crate::futures_util`].
    pub fn stream(self) -> futures_util::stream::BoxStream<'a, crate::core::Result<Project>> {
        let first = self.start_at.unwrap_or(0);

        crate::core::stream_pages(self, first, |mut request, position| async move {
            request.start_at = Some(position);
            let page = request.send().await?;
            let items = page.values;
            Ok(crate::core::PageStep::offset(items, page.start_at, page.is_last, Some(page.total), None))
        })
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Page<Project>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(SearchProjectsRequest, Page<Project>);

/// Returns the [project details](https://confluence.atlassian.com/x/ahLpNw) for a project.
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
#[derive(Clone)]
pub struct GetProjectRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
    expand: Option<Vec<GetProjectRequestExpandValue>>,
    properties: Option<Vec<String>>,
}

impl<'a> GetProjectRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id_or_key: impl Into<String>) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into(), expand: None, properties: None }
    }

    /// Use [expand](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#expansion) to include additional information in the response. This parameter accepts a comma-separated list. Note that the project description, issue types, and project lead are included in all responses by default. Expand options include:
    ///
    ///  *  `description` The project description.
    ///  *  `issueTypes` The issue types associated with the project.
    ///  *  `lead` The project lead.
    ///  *  `projectKeys` All project keys associated with the project.
    ///  *  `issueTypeHierarchy` The project issue type hierarchy.
    #[must_use]
    pub fn expand(mut self, value: impl IntoIterator<Item = impl Into<GetProjectRequestExpandValue>>) -> Self {
        self.expand = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// A list of project properties to return for the project. This parameter accepts a comma-separated list. Note that only the properties named here are returned in `properties` in the response; that object is empty when this parameter is omitted.
    #[must_use]
    pub fn properties(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.properties = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/project/{}", crate::core::encode_path_segment(&self.project_id_or_key)),
        );

        if let Some(value) = &self.expand {
            config.query.push((
                "expand".to_owned(),
                crate::core::QueryValue::Scalar(value.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")),
            ));
        }

        if let Some(value) = &self.properties {
            config.query.push(("properties".to_owned(), crate::core::QueryValue::List(value.clone())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Project> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetProjectRequest, Project);

/// Updates the [project details](https://confluence.atlassian.com/x/ahLpNw) of a project.
///
/// All parameters are optional in the body of the request. Schemes will only be updated if they are included in the request, any omitted schemes will be left unchanged.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg). is only needed when changing the schemes or project key. Otherwise you will only need *Administer Projects* [project permission](https://confluence.atlassian.com/x/yodKLg)
#[derive(Clone)]
pub struct UpdateProjectRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
    expand: Option<Vec<UpdateProjectRequestExpandValue>>,
    update_project_details: UpdateProjectDetails,
}

impl<'a> UpdateProjectRequest<'a> {
    fn new(
        client: &'a crate::core::Client,
        project_id_or_key: impl Into<String>,
        update_project_details: UpdateProjectDetails,
    ) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into(), update_project_details, expand: None }
    }

    /// Use [expand](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#expansion) to include additional information in the response. This parameter accepts a comma-separated list. Note that the project description, issue types, and project lead are included in all responses by default. Expand options include:
    ///
    ///  *  `description` The project description.
    ///  *  `issueTypes` The issue types associated with the project.
    ///  *  `lead` The project lead.
    ///  *  `projectKeys` All project keys associated with the project.
    #[must_use]
    pub fn expand(mut self, value: impl IntoIterator<Item = impl Into<UpdateProjectRequestExpandValue>>) -> Self {
        self.expand = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::PUT,
            format!("/rest/api/3/project/{}", crate::core::encode_path_segment(&self.project_id_or_key)),
        );

        if let Some(value) = &self.expand {
            config.query.push((
                "expand".to_owned(),
                crate::core::QueryValue::Scalar(value.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")),
            ));
        }

        let body = match serde_json::to_value(&self.update_project_details)? {
            serde_json::Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };

        config.body = Some(crate::core::Body::Json(serde_json::Value::Object(body)));

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Project> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(UpdateProjectRequest, Project);

/// Deletes a project.
///
/// You can't delete a project if it's archived. To delete an archived project, restore the project and then delete it. To restore a project, use the Jira UI.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct DeleteProjectRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
    enable_undo: Option<bool>,
}

impl<'a> DeleteProjectRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id_or_key: impl Into<String>) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into(), enable_undo: None }
    }

    /// Whether this project is placed in the Jira recycle bin where it will be available for restoration.
    #[must_use]
    pub fn enable_undo(mut self, value: bool) -> Self {
        self.enable_undo = Some(value);

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::DELETE,
            format!("/rest/api/3/project/{}", crate::core::encode_path_segment(&self.project_id_or_key)),
        );

        if let Some(value) = &self.enable_undo {
            config.query.push(("enableUndo".to_owned(), crate::core::QueryValue::Scalar(value.to_string())));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<()> {
        self.client.send_empty(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(DeleteProjectRequest, ());

/// Archives a project. You can't delete a project if it's archived. To delete an archived project, restore the project and then delete it. To restore a project, use the Jira UI.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct ArchiveProjectRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
}

impl<'a> ArchiveProjectRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id_or_key: impl Into<String>) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/api/3/project/{}/archive", crate::core::encode_path_segment(&self.project_id_or_key)),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<()> {
        self.client.send_empty(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(ArchiveProjectRequest, ());

/// **Experimental.** Deletes a project asynchronously.
///
/// This operation is:
///
///  *  transactional, that is, if part of the delete fails the project is not deleted.
///  *  [asynchronous](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#async). Follow the `location` link in the response to determine the status of the task and use [Get task](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-task/#api-rest-api-3-task-taskId-get) to obtain subsequent updates.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg).
#[derive(Clone)]
pub struct DeleteProjectAsynchronouslyRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
}

impl<'a> DeleteProjectAsynchronouslyRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id_or_key: impl Into<String>) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/api/3/project/{}/delete", crate::core::encode_path_segment(&self.project_id_or_key)),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<TaskProgressObject> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(DeleteProjectAsynchronouslyRequest, TaskProgressObject);

/// **Experimental.** Restores a project that has been archived or placed in the Jira recycle bin.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:**
///
///  *  *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg)for Company managed projects.
///  *  *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg) or *Administer projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project for Team managed projects.
#[derive(Clone)]
pub struct RestoreRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
}

impl<'a> RestoreRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id_or_key: impl Into<String>) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::POST,
            format!("/rest/api/3/project/{}/restore", crate::core::encode_path_segment(&self.project_id_or_key)),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Project> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(RestoreRequest, Project);

/// Returns the valid statuses for a project. The statuses are grouped by issue type, as each project has a set of valid issue types and each issue type has a set of valid statuses.
///
/// This operation can be accessed anonymously.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Browse Projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
#[derive(Clone)]
pub struct GetAllStatusesRequest<'a> {
    client: &'a crate::core::Client,
    project_id_or_key: String,
}

impl<'a> GetAllStatusesRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id_or_key: impl Into<String>) -> Self {
        Self { client, project_id_or_key: project_id_or_key.into() }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/project/{}/statuses", crate::core::encode_path_segment(&self.project_id_or_key)),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<Vec<IssueTypeWithStatus>> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetAllStatusesRequest, Vec<IssueTypeWithStatus>);

/// Get the issue type hierarchy for a next-gen project.
///
/// The issue type hierarchy for a project consists of:
///
///  *  *Epic* at level 1 (optional).
///  *  One or more issue types at level 0 such as *Story*, *Task*, or *Bug*. Where the issue type *Epic* is defined, these issue types are used to break down the content of an epic.
///  *  *Subtask* at level -1 (optional). This issue type enables level 0 issue types to be broken down into components. Issues based on a level -1 issue type must have a parent issue.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Browse projects* [project permission](https://confluence.atlassian.com/x/yodKLg) for the project.
#[derive(Clone)]
pub struct GetHierarchyRequest<'a> {
    client: &'a crate::core::Client,
    project_id: i64,
}

impl<'a> GetHierarchyRequest<'a> {
    fn new(client: &'a crate::core::Client, project_id: i64) -> Self {
        Self { client, project_id }
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!("/rest/api/3/project/{}/hierarchy", self.project_id),
        );

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<ProjectIssueTypeHierarchy> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetHierarchyRequest, ProjectIssueTypeHierarchy);

/// Gets a [notification scheme](https://confluence.atlassian.com/x/8YdKLg) associated with the project.
///
/// **[Permissions](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#permissions) required:** *Administer Jira* [global permission](https://confluence.atlassian.com/x/x4dKLg) or *Administer Projects* [project permission](https://confluence.atlassian.com/x/yodKLg).
#[derive(Clone)]
pub struct GetNotificationSchemeForProjectRequest<'a> {
    client: &'a crate::core::Client,
    project_key_or_id: String,
    expand: Option<Vec<GetNotificationSchemeForProjectRequestExpandValue>>,
}

impl<'a> GetNotificationSchemeForProjectRequest<'a> {
    fn new(client: &'a crate::core::Client, project_key_or_id: impl Into<String>) -> Self {
        Self { client, project_key_or_id: project_key_or_id.into(), expand: None }
    }

    /// Use [expand](https://developer.atlassian.com/cloud/jira/platform/rest/v3/intro#expansion) to include additional information in the response. This parameter accepts a comma-separated list. Expand options include:
    ///
    ///  *  `all` Returns all expandable information
    ///  *  `field` Returns information about any custom fields assigned to receive an event
    ///  *  `group` Returns information about any groups assigned to receive an event
    ///  *  `notificationSchemeEvents` Returns a list of event associations. This list is returned for all expandable information
    ///  *  `projectRole` Returns information about any project roles assigned to receive an event
    ///  *  `user` Returns information about any users assigned to receive an event
    #[must_use]
    pub fn expand(
        mut self,
        value: impl IntoIterator<Item = impl Into<GetNotificationSchemeForProjectRequestExpandValue>>,
    ) -> Self {
        self.expand = Some(value.into_iter().map(Into::into).collect());

        self
    }

    /// The request as the transport will send it.
    pub fn config(&self) -> crate::core::Result<crate::core::RequestConfig> {
        let mut config = crate::core::RequestConfig::new(
            crate::core::Method::GET,
            format!(
                "/rest/api/3/project/{}/notificationscheme",
                crate::core::encode_path_segment(&self.project_key_or_id)
            ),
        );

        if let Some(value) = &self.expand {
            config.query.push((
                "expand".to_owned(),
                crate::core::QueryValue::Scalar(value.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")),
            ));
        }

        Ok(config)
    }

    /// Sends the request.
    pub async fn send(self) -> crate::core::Result<NotificationScheme> {
        self.client.send(&self.config()?).await
    }

    /// Sends the request and hands back the body unmodelled.
    pub async fn send_raw(self) -> crate::core::Result<serde_json::Value> {
        self.client.send_raw(&self.config()?).await
    }
}

await_request!(GetNotificationSchemeForProjectRequest, NotificationScheme);
