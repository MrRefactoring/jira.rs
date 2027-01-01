use std::future::Future;

use futures_util::stream::{self, BoxStream, StreamExt, TryStreamExt};

use crate::core::Result;

pub(crate) struct PageStep<T, P> {
    items: Vec<T>,
    next: Option<P>,
    cursor: bool,
}

impl<T, P> PageStep<T, P> {
    pub(crate) fn new(items: Vec<T>, next: Option<P>) -> Self {
        Self { items, next, cursor: false }
    }
}

#[cfg(any(feature = "agile", feature = "cloud", feature = "teams", feature = "server"))]
impl<T> PageStep<T, Option<String>> {
    pub(crate) fn token(items: Vec<T>, next: Option<String>, last: Option<bool>) -> Result<Self> {
        let token = next.filter(|token| !token.trim().is_empty());
        if last == Some(false) && token.is_none() {
            return Err(crate::core::Error::Pagination("A non-final page has no continuation token."));
        }
        Ok(Self::cursor(items, token.map(Some), last == Some(true)))
    }
}

#[cfg(any(feature = "server", feature = "assets-server"))]
impl<T> PageStep<T, (i64, Option<i64>)> {
    pub(crate) fn numbered(
        items: Vec<T>,
        position: (i64, Option<i64>),
        number: Option<i64>,
        size: Option<i64>,
        total: Option<i64>,
        last: bool,
    ) -> Result<Self> {
        let (page, skipped) = position;
        if number.is_some_and(|number| number != page) {
            return Err(crate::core::Error::Pagination("The server returned a different page number."));
        }
        let count = items.len() as i64;
        let size = size.filter(|size| *size > 0).unwrap_or(count);
        let skipped = skipped.unwrap_or_else(|| page.saturating_sub(1).max(0).saturating_mul(size));
        let seen = skipped.saturating_add(count);
        let next = if count > 0 && !last && total.is_none_or(|total| seen < total) {
            let next = page.checked_add(1).ok_or(crate::core::Error::Pagination("Page number overflow."))?;
            Some((next, Some(seen)))
        } else {
            None
        };
        Ok(Self::new(items, next))
    }
}

#[cfg(feature = "cloud")]
impl<T> PageStep<T, i64> {
    pub(crate) fn user_window(items: Vec<T>, start: i64, size: i64, last: bool) -> Self {
        let next = start.saturating_add(size);
        Self::new(items, (!last && size > 0 && next < 1000).then_some(next))
    }
}

core_gate! { cursor_pages {
impl<T, P> PageStep<T, P> {
    pub(crate) fn cursor(items: Vec<T>, next: Option<P>, last: bool) -> Self {
        let next = next.filter(|_| !last);
        Self { cursor: true, ..Self::new(items, next) }
    }
}
} }

core_gate! { offset_from_pages {
impl<T> PageStep<T, i64> {
    core_gate! { offset_pages {
        pub(crate) fn offset(items: Vec<T>, start: i64, last: bool, total: Option<i64>, size: Option<i64>) -> Self {
            Self::offset_from(items, start, last, total, size, 0, None)
        }
    } }

    pub(crate) fn offset_from(
        items: Vec<T>,
        start: i64,
        last: bool,
        total: Option<i64>,
        size: Option<i64>,
        base: i64,
        stride: Option<i64>,
    ) -> Self {
        let count = items.len() as i64;
        let next = start.saturating_add(stride.filter(|stride| *stride > 0).unwrap_or(count));
        let short = total.is_none() && size.is_some_and(|size| count < size);
        Self::new(
            items,
            (count > 0 && !last && total.is_none_or(|total| start.saturating_add(count) < total.saturating_add(base)) && !short).then_some(next),
        )
    }
}
} }

#[cfg(feature = "admin")]
pub(crate) fn cursor_from_url(next: Option<String>) -> Result<Option<String>> {
    let Some(next) = next.filter(|next| !next.is_empty()) else {
        return Ok(None);
    };
    let Some((_, query)) = next.split_once('?') else {
        return Ok(None);
    };
    let query = query.split('#').next().unwrap_or_default();
    Ok(form_urlencoded::parse(query.as_bytes())
        .find(|(name, _)| name == "cursor")
        .map(|(_, cursor)| cursor.into_owned())
        .filter(|cursor| !cursor.is_empty()))
}

pub(crate) fn stream_pages<'a, R, P, T, F, Fut>(request: R, first: P, fetch: F) -> BoxStream<'a, Result<T>>
where
    R: Clone + Send + 'a,
    P: Clone + Ord + std::hash::Hash + Send + 'a,
    T: Send + 'a,
    F: Fn(R, P) -> Fut + Send + 'a,
    Fut: Future<Output = Result<PageStep<T, P>>> + Send + 'a,
{
    let state = (request, Some(first), fetch, std::collections::HashSet::new());
    stream::try_unfold(state, |(request, position, fetch, mut visited)| async move {
        let Some(position) = position else {
            return Ok::<_, crate::core::Error>(None);
        };

        let step = fetch(request.clone(), position.clone()).await?;

        if step.cursor {
            visited.insert(position);

            if step.next.as_ref().is_some_and(|next| visited.contains(next)) {
                return Err(crate::core::Error::Pagination("The server returned a previously visited cursor."));
            }
        } else if step.next.as_ref().is_some_and(|next| next <= &position) {
            return Err(crate::core::Error::Pagination("The server returned a page that does not advance."));
        }

        Ok(Some((stream::iter(step.items.into_iter().map(Ok)), (request, step.next, fetch, visited))))
    })
    .try_flatten()
    .boxed()
}

#[cfg(test)]
mod tests {
    use super::*;

    core_gate! { offset_pages {
    fn pages(all: &'static [u8], size: usize, first: i64) -> BoxStream<'static, Result<u8>> {
        stream_pages((), first, move |(), offset| async move {
            let items = all.iter().skip(offset as usize).take(size).copied().collect();
            Ok(PageStep::offset(items, offset, offset as usize + size >= all.len(), None, None))
        })
    }

    #[tokio::test]
    async fn walks_every_page_from_the_first_to_the_last() {
        let read: Vec<u8> = pages(&[1, 2, 3, 4, 5], 2, 0).try_collect().await.unwrap();
        assert_eq!(read, [1, 2, 3, 4, 5]);
    }

    #[tokio::test]
    async fn starts_where_the_request_pointed() {
        let read: Vec<u8> = pages(&[1, 2, 3, 4, 5], 2, 3).try_collect().await.unwrap();
        assert_eq!(read, [4, 5]);
    }

    #[tokio::test]
    async fn stops_at_an_empty_page_rather_than_asking_forever() {
        let read: Vec<u8> = stream_pages((), 0, |(), offset| async move {
            Ok(PageStep::offset(Vec::<u8>::new(), offset, false, None, None))
        })
        .try_collect()
        .await
        .unwrap();
        assert!(read.is_empty());
    }

    #[tokio::test]
    async fn stops_at_the_first_failure() {
        let mut read = stream_pages((), 0, |(), offset| async move {
            if offset == 0 {
                Ok(PageStep::offset(vec![1u8], offset, false, None, None))
            } else {
                Err(crate::core::Error::config("the second page is refused"))
            }
        });
        assert_eq!(read.try_next().await.unwrap(), Some(1));
        assert!(read.try_next().await.is_err());
        assert_eq!(read.try_next().await.unwrap(), None);
    }

    #[test]
    fn stops_at_total() {
        assert!(PageStep::offset(vec![1u8, 2], 0, false, Some(2), None).next.is_none());
    }
    } }

    #[cfg(feature = "user-provisioning")]
    #[test]
    fn one_based_offset_advances_by_page_size_until_past_total() {
        assert_eq!(PageStep::offset_from(vec![1u8, 2], 1, false, Some(3), None, 1, Some(2)).next, Some(3));
        assert!(PageStep::offset_from(vec![3u8], 3, false, Some(3), None, 1, Some(2)).next.is_none());
    }

    #[cfg(feature = "user-provisioning")]
    #[test]
    fn one_based_offset_stops_on_empty_page() {
        assert!(PageStep::offset_from(Vec::<u8>::new(), 1, false, Some(3), None, 1, Some(2)).next.is_none());
    }

    core_gate! { offset_pages {
    #[test]
    fn stops_at_short_page() {
        assert_eq!(PageStep::offset(vec![1u8], 0, false, Some(3), Some(2)).next, Some(1));
        assert!(PageStep::offset(vec![1u8], 0, false, None, Some(2)).next.is_none());
    }
    } }

    core_gate! { cursor_pages {
    #[tokio::test]
    async fn detects_cursor_cycles_across_empty_pages() {
        let mut pages = stream_pages((), 0, |(), position| async move {
            Ok(PageStep::cursor(Vec::<u8>::new(), Some(1 - position), false))
        });
        assert!(matches!(pages.next().await, Some(Err(crate::core::Error::Pagination(_)))));
    }

    #[test]
    fn stops_at_absent_cursor() {
        assert!(PageStep::cursor(vec![1u8], None::<String>, false).next.is_none());
    }

    #[tokio::test]
    async fn rejects_a_repeated_cursor() {
        let mut pages = stream_pages((), 1, |(), position| async move {
            Ok(PageStep::cursor(vec![1u8], Some(position), false))
        });
        assert!(matches!(pages.next().await, Some(Err(crate::core::Error::Pagination(_)))));
    }
    } }

    core_gate! { offset_pages {
    #[test]
    fn stops_at_last_page() {
        assert!(PageStep::offset(vec![1u8], 0, true, None, None).next.is_none());
    }
    } }

    #[cfg(feature = "admin")]
    #[test]
    fn extracts_cursor_from_absolute_and_relative_urls() {
        assert_eq!(
            cursor_from_url(Some("https://api.example.org/v1/users?cursor=next%2Bpage".into())).unwrap(),
            Some("next+page".into())
        );
        assert_eq!(cursor_from_url(Some("/v1/users?limit=2&cursor=second".into())).unwrap(), Some("second".into()));
        assert_eq!(cursor_from_url(Some("?cursor=third".into())).unwrap(), Some("third".into()));
    }

    #[cfg(feature = "admin")]
    #[test]
    fn absent_empty_or_missing_cursor_ends_walk() {
        assert_eq!(cursor_from_url(None).unwrap(), None);
        assert_eq!(cursor_from_url(Some(String::new())).unwrap(), None);
        assert_eq!(cursor_from_url(Some("/v1/users".into())).unwrap(), None);
        assert_eq!(cursor_from_url(Some("/v1/users?cursor=".into())).unwrap(), None);
        assert_eq!(cursor_from_url(Some("/v1/users?limit=2".into())).unwrap(), None);
    }

    #[cfg(feature = "admin")]
    #[test]
    fn ignores_fragment_after_query() {
        assert_eq!(
            cursor_from_url(Some("/v1/users?cursor=next%2Bpage#section?cursor=wrong".into())).unwrap(),
            Some("next+page".into())
        );
    }
}
