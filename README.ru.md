<img alt="jira.rs — клиент Jira REST API для Rust" src="https://raw.githubusercontent.com/MrRefactoring/jira.rs/master/docs/logo.svg" width="420"/>

# jira — клиент Jira REST API для Rust

[![crates.io](https://img.shields.io/crates/v/jira.svg?style=flat-square)](https://crates.io/crates/jira)
[![docs.rs](https://img.shields.io/docsrs/jira?style=flat-square)](https://docs.rs/jira)
[![build status](https://img.shields.io/github/actions/workflow/status/mrrefactoring/jira.rs/.github/workflows/ci.yaml?branch=master&style=flat-square)](https://github.com/MrRefactoring/jira.rs/actions/workflows/ci.yaml)
[![license](https://img.shields.io/crates/l/jira?style=flat-square)](https://github.com/MrRefactoring/jira.rs/blob/master/LICENSE)
[![MSRV](https://img.shields.io/badge/MSRV-1.91-blue?style=flat-square&logo=rust)](https://blog.rust-lang.org/)

> [English](README.md) · 🌐 **Русский**

## О крейте

**jira** — асинхронный Rust-клиент для Atlassian Jira REST API — Jira Cloud и Jira Data Center на своих серверах, —
Rust-версия [jira.js](https://github.com/MrRefactoring/jira.js). Каждый эндпоинт, параметр и модель типизированы, а у
постраничных запросов есть `stream()`. Покрывает:

- **[Jira Cloud platform API](https://developer.atlassian.com/cloud/jira/platform/rest/)** - задачи, проекты, поля, workflow
- **[Jira Agile API](https://developer.atlassian.com/cloud/jira/software/rest/intro/)** - спринты, доски, бэклог
- **[Jira Service Management API](https://developer.atlassian.com/cloud/jira/service-desk/rest/intro/)** - запросы, очереди, организации
- **[Assets API](https://developer.atlassian.com/cloud/assets/rest/)** - база данных управления конфигурациями, в Cloud и Data Center
- **[Teams API](https://developer.atlassian.com/platform/teams/rest/v1/)** - команды и их участники
- **[Workspace Events](https://developer.atlassian.com/cloud/admin/audit-log/rest/intro/)** - журнал аудита Jira Cloud
- **[Organization APIs](https://developer.atlassian.com/cloud/admin/organization/rest/)** - администрирование, управление пользователями и SCIM
- **[Jira Data Center API](https://developer.atlassian.com/server/jira/platform/rest/)** - Jira на своих серверах, платформа и Agile в одной поверхности
- **[Jira Service Management Data Center API](https://developer.atlassian.com/server/jira-servicedesk/rest/)** - запросы, очереди, типы запросов и организации на своих серверах

## Установка

```sh
cargo add jira
```

Нужен Rust 1.91 или новее и рантайм Tokio.

Экспериментальные методы помечены в rustdoc. Их сигнатуры могут измениться вместе с API Atlassian без периода устаревания. Для таких запросов JSM клиент сам добавляет `X-ExperimentalApi`.

## Быстрый пример

```rust,no_run
use jira::{Auth, Client};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::builder()
        .host("https://your-domain.atlassian.net")
        .auth(Auth::api_token("you@example.com", "YOUR_API_TOKEN"))
        .build()?;

    let jira = jira::cloud::CloudClient::new(client);

    let myself = jira.myself().get_current_user().send().await?;

    println!("{}", myself.display_name.unwrap_or_default());

    Ok(())
}
```

`host` — это адрес сайта без пути. Путь к API указывается в каждом запросе.

Транспорт создаётся **один раз** и передаётся всем поверхностям. Под OAuth 2.0 каждый транспорт хранит свой токен, а
Atlassian ротирует refresh-токен при каждом обновлении, поэтому второй транспорт обесценит первый.

```rust,no_run
use jira::Client;

fn surfaces(client: Client) {
    let jira = jira::cloud::CloudClient::new(client.clone());
    let agile = jira::agile::AgileClient::new(client);
}
```

Каждая операция — билдер: обязательные параметры передаются аргументами, необязательные задаются методами.

```rust,no_run
use jira::cloud::{CloudClient, SearchAndReconcileResults};

async fn latest_issues(jira: &CloudClient) -> jira::Result<SearchAndReconcileResults> {
    jira.issue_search()
        .search_issues()
        .jql("project = PROJ ORDER BY created DESC")
        .max_results(50)
        .fields(["summary", "status"])
        .send()
        .await
}
```

## Поиск по JQL

Передайте в `.jql()` строку, результат макроса `jql!` или запрос, собранный через `fields` и `functions`.
Для стандартных полей IDE подсказывает доступные операции. Значения строк экранируются.

[Примеры JQL](https://github.com/MrRefactoring/jira.rs/blob/v0.6.1/docs/jql.md) · [Поля и функции](https://github.com/MrRefactoring/jira.rs/blob/v0.6.1/docs/jql-reference.md) · [Переход с 0.5](https://github.com/MrRefactoring/jira.rs/blob/v0.6.1/docs/migration.md)

```rust,no_run
use jira::cloud::{CloudClient, SearchAndReconcileResults};
use jira::jql;

async fn my_open_issues(jira: &CloudClient, typed: &str) -> jira::Result<SearchAndReconcileResults> {
    let query = jql! {
        project: "PROJ",
        summary: { contains: typed },
        status: { not_in: ["Done", "Closed"] },
        assignee: current_user(),
        order_by: { created: desc },
    };

    jira.issue_search().search_issues().jql(query).fields(["summary", "status"]).send().await
}
```

Без `fields` поиск возвращает только идентификаторы. Системные поля типизированы, кастомные приходят под ключами
конкретного сайта, и `Extensible::custom` читает их в ваш собственный тип:

```rust,no_run
use jira::Extensible;
use jira::cloud::SearchAndReconcileResults;
use serde::Deserialize;

#[derive(Deserialize)]
struct Estimation {
    #[serde(rename = "customfield_10016")]
    story_points: Option<f64>,
}

fn print_estimates(page: SearchAndReconcileResults) -> Result<(), serde_json::Error> {
    for issue in page.issues.unwrap_or_default() {
        let fields = issue.fields.unwrap_or_default();
        let estimation: Estimation = fields.custom()?;

        println!("{} — {} ({:?})", issue.key.unwrap_or_default(), fields.summary.unwrap_or_default(), estimation.story_points);
    }

    Ok(())
}
```

Запись принимает ту же структуру, `with_custom` добавляет в неё ваши поля:

```rust,no_run
use jira::Extensible;
use jira::cloud::{CloudClient, IssueFields, IssueTypeDetails, IssueUpdateDetails, Project};
use serde::Serialize;

#[derive(Serialize)]
struct Estimation {
    #[serde(rename = "customfield_10016")]
    story_points: Option<f64>,
}

async fn create_estimated_task(jira: &CloudClient) -> jira::Result<()> {
    let fields = IssueFields {
        project: Some(Project { key: Some("PROJ".into()), ..Default::default() }),
        issuetype: Some(IssueTypeDetails { name: Some("Task".into()), ..Default::default() }),
        summary: Some("Ротировать ключ подписи".into()),
        ..Default::default()
    }
    .with_custom(Estimation { story_points: Some(5.0) })?;

    jira.issues()
        .create_issue(IssueUpdateDetails { fields: Some(fields), ..Default::default() })
        .send()
        .await?;

    Ok(())
}
```

Ключ, который уже есть в структуре, например `summary`, отклоняется. `with` задаёт один ключ.

Если у запроса есть `stream()`, он проходит его страницы; у Data Center `issue_worklogs().get_issue_worklog()` поток состоит из одного запроса, который возвращает все записи:

```rust,no_run
use jira::cloud::CloudClient;
use jira::futures_util::TryStreamExt;
use jira::jql::field;

async fn print_issue_keys(jira: &CloudClient) -> jira::Result<()> {
    let mut issues = jira
        .issue_search()
        .search_issues()
        .jql(field("project").eq("PROJ").order_by_desc("created"))
        .fields(["summary"])
        .expand(["changelog"])
        .stream();

    while let Some(issue) = issues.try_next().await? {
        println!("{}", issue.key.unwrap_or_default());
    }

    Ok(())
}
```

Например, поиск проектов тоже предоставляет поток:

```rust,no_run
use jira::cloud::CloudClient;
use jira::futures_util::TryStreamExt;

async fn print_project_keys(jira: &CloudClient) -> jira::Result<()> {
    let mut projects = jira.projects().search_projects().stream();

    while let Some(project) = projects.try_next().await? {
        println!("{}", project.key.unwrap_or_default());
    }

    Ok(())
}
```

## Работа с задачами

Вызов `.await` у сгенерированного запроса возвращает один ответ. Метод `.stream()` читает элементы постранично по мере необходимости. Метод `search` собирает задачи до заданного лимита.

```no_run
use jira::cloud::CloudClient;
use jira::jql::field;

async fn review(jira: &CloudClient) -> Result<(), Box<dyn std::error::Error>> {
    let issues = jira.search(field("project").eq("EX"))
        .select(["summary", "status"])
        .limit(10)
        .await?;
    if let Some(key) = issues.first().and_then(|issue| issue.key.as_deref()) {
        let issue = jira.issue_ref(key);
        let update = issue.add_labels(&["review"]).select(["summary"]);
        let updated = update.await?;
        println!("{:?}", updated.key);
    }
    Ok(())
}
```

[Как работать с пользовательскими полями, последовательными изменениями и массовыми операциями Cloud](https://github.com/MrRefactoring/jira.rs/blob/v0.6.1/docs/issue-operations.md).

## Cloud и Data Center

Для общей операции в Cloud и Data Center совпадают сервисный аксессор, имя метода, позиционные параметры и имена типов моделей там, где это допускают API. Операции Jira Software находятся в `AgileClient` для Cloud и в `ServerClient` для Data Center. Для примера ниже включите флаг `server` и создайте транспорт с учётными данными соответствующей платформы.

```rust,no_run
use jira::{Auth, Client};
use jira::futures_util::TryStreamExt;

async fn cloud_projects() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::builder()
        .host("https://your-domain.atlassian.net")
        .auth(Auth::api_token("you@example.com", "YOUR_API_TOKEN"))
        .build()?;
    let jira = jira::cloud::CloudClient::new(client);

    let mut projects = jira.projects().search_projects().stream();

    while let Some(project) = projects.try_next().await? {
        println!("{}", project.key.unwrap_or_default());
    }

    Ok(())
}

async fn data_center_projects() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::builder()
        .host("https://jira.example.com")
        .auth(Auth::bearer("YOUR_PAT"))
        .build()?;
    let jira = jira::server::ServerClient::new(client);

    let mut projects = jira.projects().search_projects().stream();

    while let Some(project) = projects.try_next().await? {
        println!("{}", project.key.unwrap_or_default());
    }

    Ok(())
}
```

Сохраняются различия: Cloud использует `account_id`, Data Center — `username`; ответы иногда имеют разные модели или обёртки. `projects().create_project()` в Cloud принимает `key`, `lead_account_id` и `name`, а в Data Center — `ProjectInput`. У `workflow_schemes().update_workflow_mapping()` и `workflow_scheme_drafts().update_draft_workflow_mapping()` Cloud принимает имя и отображение типов задач позиционно, а Data Center — `WorkflowMapping`. Некоторые значения параметров перечислены как варианты enum только на одной стороне; вызов со строковыми литералами переносим между платформами. Подробности — в [матрице соответствия Cloud и Data Center](docs/parity.md).

## Аутентификация

```rust
use jira::{Auth, core::{OAuth2Config, OAuth2ServerConfig}};

// Jira Cloud: адрес учётной записи и выпущенный для неё API-токен.
let basic = Auth::api_token("you@example.com", "YOUR_API_TOKEN");

// Data Center: персональный токен доступа, который 8.14 и новее предпочитают.
let bearer = Auth::bearer("YOUR_PAT");

// Data Center: локальная учётная запись и её пароль.
let password = Auth::password("username", "password");

// Jira Cloud OAuth 2.0 (3LO). Клиент обновляет токен заранее, один раз повторяет запрос после 401
// и ходит через шлюз Atlassian, поэтому `host` не нужен.
let oauth = Auth::oauth2(OAuth2Config {
    refresh_token: Some("...".to_owned()),
    client_id: Some("...".to_owned()),
    client_secret: Some("...".to_owned()),
    ..OAuth2Config::default()
});

// OAuth 2.0 против собственного провайдера Data Center.
let oauth_server = Auth::oauth2_server(OAuth2ServerConfig {
    refresh_token: Some("...".to_owned()),
    client_id: Some("...".to_owned()),
    client_secret: Some("...".to_owned()),
    redirect_uri: Some("https://app.example.com/callback".to_owned()),
    ..OAuth2ServerConfig::default()
});
```

Atlassian ротирует refresh-токен при каждом обновлении. Сохраняйте новый через `on_token_refresh`, иначе следующее
обновление не пройдёт.

## Ошибки

Любая неудача — это `jira::Error`. Её предикаты сами читают HTTP-статус и код ошибки OAuth, поэтому проверяйте их:

```rust,no_run
use jira::Client;

async fn read_issue(client: &Client) {
    match client.get("/rest/api/3/issue/PROJ-1").send::<serde_json::Value>().await {
        Ok(issue) => println!("{issue}"),
        Err(error) if error.is_not_found() => println!("такой задачи нет — или нет прав о ней знать"),
        Err(error) if error.is_rate_limit() => println!("подождать {:?}", error.retry_after()),
        Err(error) if error.is_reauthorization_required() => println!("грант мёртв, нужна повторная авторизация"),
        Err(error) => eprintln!("{error}"),
    }
}
```

| Предикат | Что означает |
|---|---|
| `is_auth` | 401: учётные данные отсутствуют, истекли или отклонены |
| `is_scope` | 401 из-за скоупа, который приложение не запрашивало; обновление токена не поможет |
| `is_forbidden` | 403: аутентификация пройдена, но доступа нет |
| `is_not_found` | 404: ресурса нет или он вам не виден |
| `is_rate_limit` | 429: смотрите `retry_after()` |
| `is_server` | 5xx |
| `is_network` | HTTP-ответа не было вовсе |
| `is_oauth` | токен-эндпойнт отказал или cloud id не разрешился |
| `is_config` | клиент так работать не может |
| `is_schema_mismatch` | 2xx, тело которого не то, что описывает тип |

Отказ в учётных данных через `X-Seraph-LoginReason` в ответе `200` тоже сообщается как ошибка аутентификации.

## Повторы

Повторы по умолчанию выключены. Включённые, они повторяют временные сбои транспорта и ответы 502, 503 и 504, но
никогда не повторяют 4xx, 429 и 500:

```rust,no_run
use jira::{Client, RetryConfig};
use std::time::Duration;

fn retrying_client() -> jira::Result<Client> {
    Client::builder()
        .host("https://your-domain.atlassian.net")
        .retry(RetryConfig { max_attempts: 3, initial_delay: Duration::from_millis(500), backoff_factor: 2.0 })
        .build()
}
```

`jira::with_retry` применяет ту же политику вокруг уже готового вызова.

## Отмена, прокси и таймауты

Чтобы отменить запрос, уроните его future или оберните в `tokio::time::timeout`. Прокси, таймауты и остальные
настройки транспорта задаются через собственный `reqwest::Client`:

```rust,no_run
use jira::Client;

fn proxied_client() -> Result<Client, Box<dyn std::error::Error>> {
    let http = reqwest::Client::builder()
        .proxy(reqwest::Proxy::all("http://proxy.internal:8080")?)
        .timeout(std::time::Duration::from_secs(30))
        .build()?;

    Ok(Client::builder().host("https://your-domain.atlassian.net").http_client(http).build()?)
}
```

## События аудита Cloud

Включите `audit-log` и передайте исходный ARI рабочего пространства в `jira::audit_log::AuditLogClient`. Для Basic используйте отдельный клиент с адресом `https://api.atlassian.com`. OAuth 2.0 для Cloud выбирает шлюз автоматически. Функция `audit` по-прежнему служит для проверки схем ответов.

[Изменения API, лимиты и миграция с 0.6.1](https://github.com/MrRefactoring/jira.rs/blob/master/docs/atlassian-2027.md)

## Флаги сборки

По одной фиче на поверхность API; невключённая поверхность не компилируется.

| Флаг | Поверхность |
|---|---|
| `cloud` (по умолчанию) | Jira Cloud platform: задачи, проекты, поля, воркфлоу |
| `agile` | Jira Agile: доски, спринты, бэклог |
| `service-desk` | Jira Service Management |
| `server` | Jira Data Center: платформа и Agile в одной поверхности |
| `service-desk-server` | Jira Service Management Data Center |
| `assets` / `assets-server` | Assets в Cloud и в Data Center |
| `audit-log` | События аудита рабочего пространства и асинхронные запросы |
| `admin` | Администрирование организации |
| `teams` | Teams |
| `user-management` / `user-provisioning` | Управление пользователями и SCIM-провижининг |
| `webhooks` | Типы событий и полезной нагрузки, проверка подписи доставок |

Остальные фичи, все выключены по умолчанию:

| Фича | Что добавляет |
|---|---|
| `jiff` | Каждое поле `date-time` становится `Option<jiff::Timestamp>`; нераспознанное значение становится `None` |
| `tracing` | Спан уровня `DEBUG` на каждый запрос и событие на каждую попытку; учётные данные и тела не записываются |
| `audit` | Собирает поля ответа, которые сгенерированные типы не описывают |

`jiff` меняет типы полей, а cargo объединяет фичи во всей сборке, поэтому включайте её в приложениях, а не в
библиотеках.

## Другие продукты

- [jira.js](https://github.com/MrRefactoring/jira.js): те же API для Node.js и браузеров
- [confluence.js](https://github.com/MrRefactoring/confluence.js)
- [trello.js](https://github.com/MrRefactoring/trello.js)

## Лицензия

MIT
