use gtk::{
    gio::DBusConnection,
    glib::{self, g_warning},
    prelude::{ButtonExt, WidgetExt},
    Builder, Button,
};

use crate::{
    clone_as, dbus,
    lib_utils::types::{builder_object::BuilderObject, handler_error::HandlerError},
};

pub fn handle_power(builder: &Builder, conn: &DBusConnection) -> Result<(), HandlerError> {
    let shutdown: Button = builder.get_object("shutdown-button")?;
    let reboot: Button = builder.get_object("reboot-button")?;
    let logout: Button = builder.get_object("logout-button")?;
    let lock: Button = builder.get_object("lock-button")?;

    shutdown.connect_clicked(clone_as!(
        #[strong],
        [conn],
        move |_button| {
            let conn = conn.clone();
            glib::spawn_future_local(async move {
                let res = dbus::Power::shutdown(&conn).await;

                if let Err(e) = &res {
                    g_warning!(None, "DBus call error: {e:?}");
                }
            });
        }
    ));
    reboot.connect_clicked(clone_as!(
        #[strong],
        [conn],
        move |_button| {
            let conn = conn.clone();
            glib::spawn_future_local(async move {
                let res = dbus::Power::reboot(&conn).await;

                if let Err(e) = &res {
                    g_warning!(None, "DBus call error: {e:?}");
                }
            });
        }
    ));
    logout.connect_clicked(clone_as!(
        #[strong],
        [conn],
        move |_button| {
            let conn = conn.clone();
            glib::spawn_future_local(async move {
                let res = dbus::Power::logout(&conn).await;

                if let Err(e) = &res {
                    g_warning!(None, "DBus call error: {e:?}");
                }
            });
        }
    ));
    lock.connect_clicked(clone_as!(
        #[strong],
        [conn],
        move |_button| {
            let conn = conn.clone();
            glib::spawn_future_local(async move {
                let res = dbus::Power::lock(&conn).await;

                if let Err(e) = &res {
                    g_warning!(None, "DBus call error: {e:?}");
                }
            });
        }
    ));

    shutdown.set_tooltip_text(Some("Shudown"));
    reboot.set_tooltip_text(Some("Reboot"));
    logout.set_tooltip_text(Some("Quit session"));
    lock.set_tooltip_text(Some("Lock session"));

    Ok(())
}
