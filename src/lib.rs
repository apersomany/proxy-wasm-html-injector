use proxy_wasm::traits::*;
use proxy_wasm::types::*;

proxy_wasm::main! {{
    proxy_wasm::set_log_level(LogLevel::Info);
    proxy_wasm::set_root_context(|_| -> Box<dyn RootContext> {
        Box::new(NoticeRootContext)
    });
    proxy_wasm::set_http_context(|_, _| -> Box<dyn HttpContext> {
        Box::new(NoticeHttpContext { inject: false })
    });
}}

struct NoticeRootContext;

impl Context for NoticeRootContext {}

impl RootContext for NoticeRootContext {
    fn on_configure(&mut self, _: usize) -> bool {
        self.set_shared_data("payload", self.get_plugin_configuration().as_deref(), None)
            .is_ok()
    }

    fn get_type(&self) -> Option<ContextType> {
        Some(ContextType::HttpContext)
    }
}

struct NoticeHttpContext {
    inject: bool,
}

impl Context for NoticeHttpContext {}

impl HttpContext for NoticeHttpContext {
    fn on_http_request_headers(&mut self, _: usize, _: bool) -> Action {
        self.set_http_request_header("accept-encoding", Some("identity"));
        Action::Continue
    }

    fn on_http_response_headers(&mut self, _: usize, _: bool) -> Action {
        if let Some(content_type) = self.get_http_response_header("content-type") {
            if content_type.starts_with("text/html") {
                self.inject = true;
            }
        }
        Action::Continue
    }

    fn on_http_response_body(&mut self, body_size: usize, end_of_stream: bool) -> Action {
        if self.inject && end_of_stream {
            if let (Some(data), _) = self.get_shared_data("payload") {
                self.set_http_response_body(body_size, data.len(), &data);
            }
        }
        Action::Continue
    }
}
