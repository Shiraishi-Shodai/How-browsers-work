use alloc::string::ToString;
use alloc::vec::Vec;
use alloc::string::String;

#[derive(Debug, Clone, PartialEq)]
pub struct Url {
    url: String,
    host: String,
    port: String,
    path: String,
    searchpart: String,
}

impl Url {
    pub fn new(url: String) -> Self {
        Self {
            url,
            host: "".to_string(),
            port: "".to_string(),
            path: "".to_string(),
            searchpart: "".to_string(),
        }
    }

    // ゲッターの実装
    pub fn host(&self) -> String {
        self.host.clone()
    }

    pub fn port(&self) -> String {
        self.port.clone()
    }

    pub fn path(&self) -> String {
        self.path.clone()
    }

    pub fn searchpart(&self) -> String {
        self.searchpart.clone()
    }

    pub fn parse(&mut self) -> Result<Self, String> {
        if !self.is_http() {
            return Err("Only HTTP scheme is supported.".to_string());
        }

        self.host = self.extract_host();
        self.port = self.extract_port();
        self.path = self.extract_path();
        self.searchpart = self.extract_searchpart();

        Ok(self.clone())
    }

    fn is_http(&self) -> bool {
        if self.url.contains("http://") {
        return true;
        }
        false // 値を返すために式とするため、セミコロンはつけない
    }

    // URLからホストを取得する
    fn extract_host(&self) -> String {

        let url_parts: Vec<&str> = self.url.trim_start_matches("http://")
        .splitn(2, "/") // [example.com, path...]
        .collect(); // 可変長の配列に変換

    // :が見つかったインデックスがSome(x)の形なら、中身をindexという変数に束縛して処理する
    // indexの名前は何でもいい。(aでもiでも)
        if let Some(a) = url_parts[0].find(":") {
            url_parts[0][..a].to_string()
        } else {
            url_parts[0].to_string()
        }
    }

    // ポートを取得する
    fn extract_port(&self) -> String {
        let url_parts: Vec<&str> = self.url.trim_start_matches("http://").splitn(2, "/").collect();

        if let Some(index) = url_parts[0].find(":") {
            url_parts[0][1 + index..].to_string()
        } else {
            "80".to_string()
        }
    }

    // パス名を取得()
    fn extract_path(&self) -> String {
        // http://example.com:8080/path?query=value => [http://example.com:8080, path?query=value]
        let url_parts : Vec<&str> = self.url.trim_start_matches("http://").splitn(2, "/").collect();

        if url_parts.len() < 2 {
            return "".to_string();
        }
        
        // path?query=value => [path, query=value]
        let path_and_searchpart : Vec<&str> = url_parts[1].splitn(2, "?").collect();
        path_and_searchpart[0].to_string()

    }

    // クエリパラメーターを取得()
    fn extract_searchpart(&self) -> String {
        // http://example.com:8080/path?query=value => [http://example.com:8080, path?query=value]
        let url_parts : Vec<&str> = self.url.trim_start_matches("http://").splitn(2, "/").collect();

        if url_parts.len() < 2 {
            return "".to_string();
        }
        
        // path?query=value => [path, query=value]
        let path_and_searchpart : Vec<&str> = url_parts[1].splitn(2, "?").collect();

        if path_and_searchpart.len() < 2 { 
            return "".to_string();
        } 

        path_and_searchpart[1].to_string()

    }

}

#[cfg(test)]
mod tests {
    use super::*;
    // テストケース1
    #[test]
    fn test_url_host() {
        let url = "http://example.com".to_string();
        let expected = Ok(Url {
            url: url.clone(),
            host: "example.com".to_string(),
            port: "80".to_string(),
            path: "".to_string(),
            searchpart: "".to_string(),
        });

        assert_eq!(expected, Url::new(url).parse());
    }

    // テストケース2
    #[test]
    fn test_url_host_port() {
        let url = "http://example.com:8888".to_string();
        let expected = Ok(Url {
            url: url.clone(),
            host: "example.com".to_string(),
            port: "8888".to_string(),
            path: "".to_string(),
            searchpart: "".to_string(),
        });

        assert_eq!(expected, Url::new(url).parse());
    }

    // テストケース3
    #[test]
    fn test_url_host_port_path() {
        let url = "http://example.com:8888/index.html".to_string();
        let expected = Ok(Url {
            url: url.clone(),
            host: "example.com".to_string(),
            port: "8888".to_string(),
            path: "index.html".to_string(),
            searchpart: "".to_string(),
        });

        assert_eq!(expected, Url::new(url).parse());
    }

    // テストケース4
    #[test]
    fn test_url_host_path() {
        let url = "http://example.com/index.html".to_string();
        let expected = Ok(Url {
            url: url.clone(),
            host: "example.com".to_string(),
            port: "80".to_string(),
            path: "index.html".to_string(),
            searchpart: "".to_string(),
        });

        assert_eq!(expected, Url::new(url).parse());
    }

    // テストケース5
    #[test]
    fn test_url_host_port_path_searchpart() {
        let url = "http://example.com:8888/index.html?a=123&b=456".to_string();
        let expected = Ok(Url {
            url: url.clone(),
            host: "example.com".to_string(),
            port: "8888".to_string(),
            path: "index.html".to_string(),
            searchpart: "a=123&b=456".to_string(),
        });

        assert_eq!(expected, Url::new(url).parse());
    }

    // テストケース6
    #[test]
    fn test_no_scheme() {
        let url = "example.com:8888".to_string();
        let expected = Err("Only HTTP scheme is supported.".to_string());
        assert_eq!(expected, Url::new(url).parse());
    }

    // テストケース7
    #[test]
    fn test_unsupport_scheme() {
        let url = "https://example.com:8888/index.html".to_string();
        let expected = Err("Only HTTP scheme is supported.".to_string());
        assert_eq!(expected, Url::new(url).parse());
    }
}