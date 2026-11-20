use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::{Cookie};
use reqwest::header::{GetAll, HeaderValue};

pub async fn parse_cookies(jar: CookieJar, cookies: GetAll<'_, HeaderValue>) -> CookieJar {
    let mut updated_jar = jar;

    for header_value in cookies {
        if let Ok(raw_cookie) = header_value.to_str() {
            let cookie: Cookie = Cookie::parse(raw_cookie.to_string()).unwrap();

            updated_jar = updated_jar.add(cookie);
        }
    }
    
    updated_jar
}