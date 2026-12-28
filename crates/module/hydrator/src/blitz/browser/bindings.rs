use crate::blitz::browser::{Area, BridgeContext, Source, resolve_blocking};
use crate::blitz::http::decode_body;
use base64::engine::general_purpose::STANDARD;
use blitz_script::ScriptDocument;
use blitz_script::boa_engine::{
    Context, JsArgs, JsError, JsNativeError, JsResult, JsString, JsValue, NativeFunction,
};
use tokio::runtime::Handle;
use tokio::sync::mpsc::Sender;

pub(in crate::blitz) fn install_native_bindings(
    document: &mut ScriptDocument,
    context: &BridgeContext,
    runtime: Handle,
    inbox: Sender<String>,
) {
    let origin = context.client.storage.origin(&context.page_url.origin().ascii_serialization());
    origin.subscribe(inbox.clone());
    let source = Source { inbox, url: context.page_url.to_string() };
    let jar = context.client.cookies.clone();
    let cookie_url = context.page_url.clone();
    let bridge = context.clone();

    document.with_js_context(|js| {
        register(js, "__cfHttpSendSync", move |args, context| {
            let request = text(args, 0, context)?;
            Ok(JsString::from(resolve_blocking(&bridge, &runtime, &request)).into())
        });
        register(js, "__cfDecodeText", |args, context| {
            let bytes =
                base64::Engine::decode(&STANDARD, text(args, 0, context)?).map_err(|_| {
                    JsNativeError::typ().with_message("response bytes are not valid base64")
                })?;
            let label = text(args, 1, context)?;
            Ok(JsString::from(decode_body(&bytes, Some(&label))).into())
        });
        register(js, "__cfCookie", move |args, context| match text(args, 0, context)?.as_str() {
            "get" => {
                let cookies = jar.blocking_lock().script_cookies_for(&cookie_url);
                Ok(JsString::from(cookies.unwrap_or_default()).into())
            }
            "set" => {
                jar.blocking_lock().set_script_cookie(&cookie_url, &text(args, 1, context)?);
                Ok(JsValue::undefined())
            }
            _ => Err(unknown_operation("cookie")),
        });
        register(js, "__cfStorage", move |args, context| {
            let area = Area::from_index(args.get_or_undefined(1).to_u32(context)?);
            match text(args, 0, context)?.as_str() {
                "length" => {
                    Ok(JsValue::from(u32::try_from(origin.length(area)).unwrap_or(u32::MAX)))
                }
                "key" => {
                    let index = args.get_or_undefined(2).to_u32(context)?;
                    Ok(optional_text(origin.key(area, index as usize)))
                }
                "get" => Ok(optional_text(origin.get(area, &text(args, 2, context)?))),
                "set" => Ok(JsValue::from(
                    origin
                        .set(area, &text(args, 2, context)?, &text(args, 3, context)?, &source)
                        .is_ok(),
                )),
                "remove" => {
                    origin.remove(area, &text(args, 2, context)?, &source);
                    Ok(JsValue::undefined())
                }
                "clear" => {
                    origin.clear(area, &source);
                    Ok(JsValue::undefined())
                }
                _ => Err(unknown_operation("storage")),
            }
        });
    });
}

fn register(
    js: &mut Context,
    name: &str,
    handler: impl Fn(&[JsValue], &mut Context) -> JsResult<JsValue> + 'static,
) {
    let function =
        unsafe { NativeFunction::from_closure(move |_, args, context| handler(args, context)) };
    js.register_global_builtin_callable(JsString::from(name), 0, function)
        .expect("native binding registers on a fresh global object");
}

fn text(args: &[JsValue], index: usize, context: &mut Context) -> JsResult<String> {
    Ok(args.get_or_undefined(index).to_string(context)?.to_std_string_lossy())
}

fn optional_text(value: Option<String>) -> JsValue {
    value.map(|text| JsString::from(text).into()).unwrap_or_else(JsValue::null)
}

fn unknown_operation(binding: &str) -> JsError {
    JsNativeError::typ().with_message(format!("unknown {binding} operation")).into()
}
