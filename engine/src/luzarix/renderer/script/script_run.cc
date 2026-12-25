// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/script/script_run.h"

#include <memory>
#include <optional>
#include <string_view>
#include <utility>

#include "base/strings/stringprintf.h"
#include "base/values.h"
#include "content/public/renderer/v8_value_converter.h"
#include "v8/include/v8-context.h"
#include "v8/include/v8-exception.h"
#include "v8/include/v8-external.h"
#include "v8/include/v8-function.h"
#include "v8/include/v8-isolate.h"
#include "v8/include/v8-message.h"
#include "v8/include/v8-microtask-queue.h"
#include "v8/include/v8-persistent-handle.h"
#include "v8/include/v8-primitive.h"
#include "v8/include/v8-promise.h"
#include "v8/include/v8-script.h"
#include "v8/include/v8-weak-callback-info.h"

namespace luzarix::renderer {

namespace {

// A promise that is waited for. The functions that hear from it hold |handle|;
// V8 collects them, and this with them, when it cannot settle any more.
struct Waiting {
  ScriptDone done;
  v8::Global<v8::External> handle;
};

std::string Text(v8::Isolate* isolate, v8::Local<v8::Value> value) {
  const v8::String::Utf8Value text(isolate, value);
  return *text ? std::string(*text, text.length()) : std::string();
}

mojom::ScriptOutcomePtr Failed(std::string exception) {
  return mojom::ScriptOutcome::New(base::Value(), "undefined",
                                   std::move(exception));
}

mojom::ScriptOutcomePtr Gave(v8::Local<v8::Context> context,
                             v8::Local<v8::Value> value) {
  v8::Isolate* isolate = v8::Isolate::GetCurrent();
  const std::unique_ptr<content::V8ValueConverter> converter =
      content::V8ValueConverter::Create();
  converter->SetDateAllowed(true);
  converter->SetRegExpAllowed(true);
  std::unique_ptr<base::Value> plain = converter->FromV8Value(value, context);
  return mojom::ScriptOutcome::New(plain ? std::move(*plain) : base::Value(),
                                   Text(isolate, value->TypeOf(isolate)),
                                   std::nullopt);
}

// What was thrown and where, as V8 itself tells it: reading the `stack` of an
// error would call the page's `Error.prepareStackTrace`.
mojom::ScriptOutcomePtr Threw(v8::Local<v8::Context> context,
                              v8::Local<v8::Value> error) {
  constexpr std::string_view kPrefix = "Uncaught ";
  if (error.IsEmpty()) {
    return Failed("The script was stopped");
  }
  v8::Isolate* isolate = v8::Isolate::GetCurrent();
  const v8::Local<v8::Message> message =
      v8::Exception::CreateMessage(isolate, error);
  std::string text = Text(isolate, message->Get());
  if (text.starts_with(kPrefix)) {
    text.erase(0, kPrefix.size());
  }
  const int line = message->GetLineNumber(context).FromMaybe(0);
  if (line > 0) {
    const std::string file = Text(isolate, message->GetScriptResourceName());
    base::StringAppendF(&text, "\n    at %s:%d:%d",
                        file.empty() ? "<anonymous>" : file.c_str(), line,
                        message->GetStartColumn() + 1);
  }
  return Failed(std::move(text));
}

// Runs the text as a block, so that the names it declares are its own and the
// same script can run again; a block gives the value of its last statement.
v8::MaybeLocal<v8::Value> Run(v8::Isolate* isolate,
                              v8::Local<v8::Context> context,
                              const std::string& expression) {
  const std::string block = "{" + expression + "\n}";
  v8::Local<v8::String> text;
  if (!v8::String::NewFromUtf8(isolate, block.data(),
                               v8::NewStringType::kNormal,
                               static_cast<int>(block.size()))
           .ToLocal(&text)) {
    return {};
  }
  // Without a name, as a script of the developer tools' console; the bracket
  // does not move the places its errors tell.
  v8::ScriptOrigin origin(v8::String::Empty(isolate),
                          /*resource_line_offset=*/0,
                          /*resource_column_offset=*/-1);
  v8::Local<v8::Script> script;
  if (!v8::Script::Compile(context, text, &origin).ToLocal(&script)) {
    return {};
  }
  return script->Run(context);
}

// The promise to wait for: |value| itself, or one that takes over what an
// object with a `then` of its own comes to.
v8::MaybeLocal<v8::Promise> PromiseOf(v8::Local<v8::Context> context,
                                      v8::Local<v8::Value> value) {
  if (value->IsPromise()) {
    return value.As<v8::Promise>();
  }
  v8::Local<v8::Promise::Resolver> resolver;
  if (!v8::Promise::Resolver::New(context).ToLocal(&resolver) ||
      resolver->Resolve(context, value).IsNothing()) {
    return {};
  }
  return resolver->GetPromise();
}

ScriptDone TakeDone(const v8::FunctionCallbackInfo<v8::Value>& info) {
  void* waiting = info.DataV2().As<v8::External>()->Value(
      v8::kExternalPointerTypeTagDefault);
  return std::move(static_cast<Waiting*>(waiting)->done);
}

void OnKept(const v8::FunctionCallbackInfo<v8::Value>& info) {
  TakeDone(info).Run(Gave(info.GetIsolate()->GetCurrentContext(), info[0]));
}

void OnBroken(const v8::FunctionCallbackInfo<v8::Value>& info) {
  TakeDone(info).Run(Threw(info.GetIsolate()->GetCurrentContext(), info[0]));
}

void OnCollected(const v8::WeakCallbackInfo<Waiting>& info) {
  info.GetParameter()->handle.Reset();
  info.SetSecondPassCallback([](const v8::WeakCallbackInfo<Waiting>& info) {
    const std::unique_ptr<Waiting> waiting(info.GetParameter());
    if (waiting->done) {
      std::move(waiting->done).Run(Failed("The promise can no longer settle"));
    }
  });
}

void Await(v8::Isolate* isolate,
           v8::Local<v8::Context> context,
           v8::Local<v8::Promise> promise,
           ScriptDone done) {
  // Deleted in OnCollected().
  auto* waiting = new Waiting{std::move(done), {}};
  const v8::Local<v8::External> data =
      v8::External::New(isolate, waiting, v8::kExternalPointerTypeTagDefault);
  waiting->handle.Reset(isolate, data);
  waiting->handle.SetWeak(waiting, &OnCollected,
                          v8::WeakCallbackType::kParameter);
  const v8::TryCatch caught(isolate);
  v8::Local<v8::Function> kept;
  v8::Local<v8::Function> broken;
  if (!v8::Function::New(context, &OnKept, data).ToLocal(&kept) ||
      !v8::Function::New(context, &OnBroken, data).ToLocal(&broken) ||
      promise->Then(context, kept, broken).IsEmpty()) {
    std::move(waiting->done).Run(Threw(context, caught.Exception()));
  }
}

}  // namespace

void RunScript(v8::Isolate* isolate,
               v8::Local<v8::Context> context,
               const std::string& expression,
               bool await_promise,
               ScriptDone done) {
  if (context.IsEmpty()) {
    std::move(done).Run(Failed("The page runs no scripts"));
    return;
  }
  const v8::Context::Scope entered(context);
  // What the script puts off to right after itself runs before this ends.
  const v8::MicrotasksScope microtasks(context,
                                       v8::MicrotasksScope::kRunMicrotasks);
  const v8::TryCatch caught(isolate);
  v8::Local<v8::Value> value;
  if (!Run(isolate, context, expression).ToLocal(&value)) {
    std::move(done).Run(Threw(context, caught.Exception()));
    return;
  }
  if (!await_promise || !value->IsObject()) {
    std::move(done).Run(Gave(context, value));
    return;
  }
  v8::Local<v8::Promise> promise;
  if (!PromiseOf(context, value).ToLocal(&promise)) {
    std::move(done).Run(Threw(context, caught.Exception()));
    return;
  }
  Await(isolate, context, promise, std::move(done));
}

}  // namespace luzarix::renderer
