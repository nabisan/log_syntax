# impl Log for Rc<L>

- STATUS: OPEN
- PRIORITY: 50
- TAGS: release

Arc<L> and &L implement Log; Rc<L> does not. The runtime is single
threaded, so Rc is the natural handle to share a log between tasks.
async_ssl examples deref (`*log`) as a workaround. Add the impl next to
the Arc one, a test, and release v0.1.1.
