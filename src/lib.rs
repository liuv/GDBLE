use godot::prelude::*;

// Module declarations
mod types;
mod runtime;
mod bluetooth_manager;
mod bluetooth_scanner;
mod ble_characteristic;
mod ble_service;
mod ble_device;

// Re-export main classes for easier access
pub use bluetooth_manager::BluetoothManager;
pub use ble_device::BleDevice;

/// GDExtension entry point
/// 
/// This struct serves as the entry point for the Godot extension.
/// All classes marked with #[derive(GodotClass)] are automatically
/// registered when the extension is loaded.
struct GdBle;

#[gdextension]
unsafe impl ExtensionLibrary for GdBle {}

/// JNI initialization for Android
/// 
/// On Android, btleplug requires the JNI environment and application context
/// to be initialized. This is done by implementing JNI_OnLoad, which is
/// called by the Android system when the library is loaded.
#[cfg(target_os = "android")]
#[no_mangle]
#[allow(non_snake_case)]
pub extern "C" fn JNI_OnLoad(vm: jni::JavaVM, res: *mut std::os::raw::c_void) -> jni::sys::jint {
    use std::ffi::c_void;
    
    let vm_ptr = vm.get_java_vm_pointer() as *mut c_void;
    unsafe {
        ndk_context::initialize_android_context(vm_ptr, res);
    }
    
    jni::JNIVersion::V6.into()
}
