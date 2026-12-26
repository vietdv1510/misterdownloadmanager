//! The Mac look's icons, written by tools/icon/mac_icons.py (which has their rules); edit that.

pub const SET: &[(&str, &str)] = &[
    (
        "tb-add-url-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4.2V19.8M4.2 12H19.8"/></svg>"##,
    ),
    (
        "tb-add-torrent-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 5.4Q4 4.2 5.2 4.2H7.8Q9 4.2 9 5.4V12.4A3 3 0 0 0 15 12.4V5.4Q15 4.2 16.2 4.2H18.8Q20 4.2 20 5.4V12.4A8 8 0 0 1 4 12.4Z"/></svg>"##,
    ),
    (
        "tb-resume-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M6.6 6.5C6.6 4.6 8.7 3.5 10.3 4.5L18.9 10Q20.9 12 18.9 14L10.3 19.5C8.7 20.5 6.6 19.4 6.6 17.5Z"/></svg>"##,
    ),
    (
        "tb-stop-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M6.800000000000001 4H8.0A1.9 1.9 0 0 1 9.9 5.9V18.1A1.9 1.9 0 0 1 8.0 20H6.800000000000001A1.9 1.9 0 0 1 4.9 18.1V5.9A1.9 1.9 0 0 1 6.800000000000001 4ZM16.0 4H17.200000000000003A1.9 1.9 0 0 1 19.1 5.9V18.1A1.9 1.9 0 0 1 17.200000000000003 20H16.0A1.9 1.9 0 0 1 14.1 18.1V5.9A1.9 1.9 0 0 1 16.0 4Z"/></svg>"##,
    ),
    (
        "tb-stop-all-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M2.6999999999999993 12A9.3 9.3 0 1 1 21.3 12A9.3 9.3 0 1 1 2.6999999999999993 12ZM9.7 8.9V15.1M14.3 8.9V15.1"/></svg>"##,
    ),
    (
        "tb-delete-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M5.5 6.4 6.3 17.8Q6.5 21.2 9.9 21.2H14.1Q17.5 21.2 17.7 17.8L18.5 6.4M3.6 6.4H20.4M8.5 6.2V5.4Q8.5 2.9 11 2.9H13Q15.5 2.9 15.5 5.4V6.2M10 10.8V16.4M14 10.8V16.4"/></svg>"##,
    ),
    (
        "tb-delete-completed-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M5.5 6.4 6.3 17.8Q6.5 21.2 9.9 21.2H14.1Q17.5 21.2 17.7 17.8L18.5 6.4M3.6 6.4H20.4M8.5 6.2V5.4Q8.5 2.9 11 2.9H13Q15.5 2.9 15.5 5.4V6.2M9 13.7 11.2 15.9 15 11.6"/></svg>"##,
    ),
    (
        "tb-delete-missing-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M13.4 2.8H8.2Q4.8 2.8 4.8 6.2V17.8Q4.8 21.2 8.2 21.2H15.8Q19.2 21.2 19.2 17.8V8.6Q19.2 7.6 18.5 6.9L15.1 3.5Q14.4 2.8 13.4 2.8ZM13.6 3V6Q13.6 8.4 16 8.4H19M9.8 12.6 14.2 17M14.2 12.6 9.8 17"/></svg>"##,
    ),
    (
        "tb-options-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12.00 2.70L12.36 2.74L12.72 2.86L13.06 3.06L13.37 3.34L13.63 3.81L13.85 4.29L14.09 4.59L14.33 4.84L14.57 5.03L14.83 5.16L15.11 5.25L15.42 5.29L15.76 5.29L16.14 5.24L16.64 5.06L17.15 4.91L17.57 4.93L17.95 5.03L18.29 5.19L18.58 5.42L18.81 5.71L18.97 6.05L19.07 6.43L19.09 6.85L18.94 7.36L18.76 7.86L18.71 8.24L18.71 8.58L18.75 8.89L18.84 9.17L18.97 9.43L19.16 9.67L19.41 9.91L19.71 10.15L20.19 10.37L20.66 10.63L20.94 10.94L21.14 11.28L21.26 11.64L21.30 12.00L21.26 12.36L21.14 12.72L20.94 13.06L20.66 13.37L20.19 13.63L19.71 13.85L19.41 14.09L19.16 14.33L18.97 14.57L18.84 14.83L18.75 15.11L18.71 15.42L18.71 15.76L18.76 16.14L18.94 16.64L19.09 17.15L19.07 17.57L18.97 17.95L18.81 18.29L18.58 18.58L18.29 18.81L17.95 18.97L17.57 19.07L17.15 19.09L16.64 18.94L16.14 18.76L15.76 18.71L15.42 18.71L15.11 18.75L14.83 18.84L14.57 18.97L14.33 19.16L14.09 19.41L13.85 19.71L13.63 20.19L13.37 20.66L13.06 20.94L12.72 21.14L12.36 21.26L12.00 21.30L11.64 21.26L11.28 21.14L10.94 20.94L10.63 20.66L10.37 20.19L10.15 19.71L9.91 19.41L9.67 19.16L9.43 18.97L9.17 18.84L8.89 18.75L8.58 18.71L8.24 18.71L7.86 18.76L7.36 18.94L6.85 19.09L6.43 19.07L6.05 18.97L5.71 18.81L5.42 18.58L5.19 18.29L5.03 17.95L4.93 17.57L4.91 17.15L5.06 16.64L5.24 16.14L5.29 15.76L5.29 15.42L5.25 15.11L5.16 14.83L5.03 14.57L4.84 14.33L4.59 14.09L4.29 13.85L3.81 13.63L3.34 13.37L3.06 13.06L2.86 12.72L2.74 12.36L2.70 12.00L2.74 11.64L2.86 11.28L3.06 10.94L3.34 10.63L3.81 10.37L4.29 10.15L4.59 9.91L4.84 9.67L5.03 9.43L5.16 9.17L5.25 8.89L5.29 8.58L5.29 8.24L5.24 7.86L5.06 7.36L4.91 6.85L4.93 6.43L5.03 6.05L5.19 5.71L5.42 5.42L5.71 5.19L6.05 5.03L6.43 4.93L6.85 4.91L7.36 5.06L7.86 5.24L8.24 5.29L8.58 5.29L8.89 5.25L9.17 5.16L9.43 5.03L9.67 4.84L9.91 4.59L10.15 4.29L10.37 3.81L10.63 3.34L10.94 3.06L11.28 2.86L11.64 2.74ZM9 12A3 3 0 1 1 15 12A3 3 0 1 1 9 12Z"/></svg>"##,
    ),
    (
        "tb-scheduler-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M7.6 4.4H16.4A4.6 4.6 0 0 1 21 9.0V16.4A4.6 4.6 0 0 1 16.4 21.0H7.6A4.6 4.6 0 0 1 3 16.4V9.0A4.6 4.6 0 0 1 7.6 4.4ZM3.2 9.8H20.8M8 2.8V6M16 2.8V6M12 12.7V15.4L13.9 16.6"/></svg>"##,
    ),
    (
        "tb-start-queue-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3.5 6H20.5M3.5 12H11M3.5 18H9.5M17 11.4V20M13.5 16.7 17 20.2 20.5 16.7"/></svg>"##,
    ),
    (
        "tb-stop-queue-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3.5 6H20.5M3.5 12H11M3.5 18H11M15.4 12.2V19.6M19.8 12.2V19.6"/></svg>"##,
    ),
    (
        "tb-preview-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M7.3 4H16.700000000000003A4.6 4.6 0 0 1 21.3 8.6V15.4A4.6 4.6 0 0 1 16.700000000000003 20H7.3A4.6 4.6 0 0 1 2.7 15.4V8.6A4.6 4.6 0 0 1 7.3 4ZM14.7 4.2V19.8"/></svg>"##,
    ),
    (
        "cat-all-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M8 3H16A5 5 0 0 1 21 8V16A5 5 0 0 1 16 21H8A5 5 0 0 1 3 16V8A5 5 0 0 1 8 3ZM12 7.3V16M8.3 12.5 12 16.2 15.7 12.5"/></svg>"##,
    ),
    (
        "cat-compressed-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4.7 3.4H19.3A2 2 0 0 1 21.3 5.4V6.6A2 2 0 0 1 19.3 8.6H4.7A2 2 0 0 1 2.7 6.6V5.4A2 2 0 0 1 4.7 3.4ZM4.3 8.6V16.6Q4.3 20.8 8.5 20.8H15.5Q19.7 20.8 19.7 16.6V8.6M10 12.6H14"/></svg>"##,
    ),
    (
        "cat-documents-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M13.4 2.8H8.2Q4.8 2.8 4.8 6.2V17.8Q4.8 21.2 8.2 21.2H15.8Q19.2 21.2 19.2 17.8V8.6Q19.2 7.6 18.5 6.9L15.1 3.5Q14.4 2.8 13.4 2.8ZM8.7 12.4H15.3M8.7 16.3H12.8"/></svg>"##,
    ),
    (
        "cat-music-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M9 17.5V6.6Q9 5 10.6 4.7L17.3 3.3Q19.6 2.8 19.6 5.1V15.4M3.4000000000000004 17.5A2.8 2.8 0 1 1 9.0 17.5A2.8 2.8 0 1 1 3.4000000000000004 17.5ZM14.0 15.4A2.8 2.8 0 1 1 19.6 15.4A2.8 2.8 0 1 1 14.0 15.4Z"/></svg>"##,
    ),
    (
        "cat-programs-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M5.4 3.1H8.2A2.3 2.3 0 0 1 10.5 5.4V8.2A2.3 2.3 0 0 1 8.2 10.5H5.4A2.3 2.3 0 0 1 3.1 8.2V5.4A2.3 2.3 0 0 1 5.4 3.1ZM5.4 13.5H8.2A2.3 2.3 0 0 1 10.5 15.8V18.599999999999998A2.3 2.3 0 0 1 8.2 20.9H5.4A2.3 2.3 0 0 1 3.1 18.599999999999998V15.8A2.3 2.3 0 0 1 5.4 13.5ZM15.8 3.1H18.599999999999998A2.3 2.3 0 0 1 20.9 5.4V8.2A2.3 2.3 0 0 1 18.599999999999998 10.5H15.8A2.3 2.3 0 0 1 13.5 8.2V5.4A2.3 2.3 0 0 1 15.8 3.1ZM15.8 13.5H18.599999999999998A2.3 2.3 0 0 1 20.9 15.8V18.599999999999998A2.3 2.3 0 0 1 18.599999999999998 20.9H15.8A2.3 2.3 0 0 1 13.5 18.599999999999998V15.8A2.3 2.3 0 0 1 15.8 13.5Z"/></svg>"##,
    ),
    (
        "cat-video-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M7.199999999999999 4.2H16.800000000000004A4.6 4.6 0 0 1 21.400000000000002 8.8V15.200000000000001A4.6 4.6 0 0 1 16.800000000000004 19.8H7.199999999999999A4.6 4.6 0 0 1 2.6 15.200000000000001V8.8A4.6 4.6 0 0 1 7.199999999999999 4.2ZM10.3 9.2V14.8L15.1 12Z"/></svg>"##,
    ),
    (
        "cat-torrents-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 5.4Q4 4.2 5.2 4.2H7.8Q9 4.2 9 5.4V12.4A3 3 0 0 0 15 12.4V5.4Q15 4.2 16.2 4.2H18.8Q20 4.2 20 5.4V12.4A8 8 0 0 1 4 12.4Z"/></svg>"##,
    ),
    (
        "cat-unfinished-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M2.6999999999999993 12A9.3 9.3 0 1 1 21.3 12A9.3 9.3 0 1 1 2.6999999999999993 12ZM12 7V12.2L15.3 14.3"/></svg>"##,
    ),
    (
        "cat-finished-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M2.6999999999999993 12A9.3 9.3 0 1 1 21.3 12A9.3 9.3 0 1 1 2.6999999999999993 12ZM7.9 12.4 10.7 15.2 16.2 9.4"/></svg>"##,
    ),
    (
        "cat-queues-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M8.8 6H20.5M8.8 12H20.5M8.8 18H20.5M3.8500000000000005 6A0.55 0.55 0 1 1 4.95 6A0.55 0.55 0 1 1 3.8500000000000005 6ZM3.8500000000000005 12A0.55 0.55 0 1 1 4.95 12A0.55 0.55 0 1 1 3.8500000000000005 12ZM3.8500000000000005 18A0.55 0.55 0 1 1 4.95 18A0.55 0.55 0 1 1 3.8500000000000005 18Z"/></svg>"##,
    ),
    (
        "cat-folder-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M2.8 7.6Q2.8 4 6.4 4H8.4Q9.8 4 10.7 5L11.6 6Q12.5 7 13.9 7H17.6Q21.2 7 21.2 10.6V16.4Q21.2 20 17.6 20H6.4Q2.8 20 2.8 16.4Z"/></svg>"##,
    ),
    (
        "cat-folder-open-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M2.8 7.6Q2.8 4 6.4 4H8.4Q9.8 4 10.7 5L11.6 6Q12.5 7 13.9 7H17.6Q21.2 7 21.2 10.6V16.4Q21.2 20 17.6 20H6.4Q2.8 20 2.8 16.4ZM3 11.2H21"/></svg>"##,
    ),
    (
        "mac-search-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4.1000000000000005 10.8A6.7 6.7 0 1 1 17.5 10.8A6.7 6.7 0 1 1 4.1000000000000005 10.8ZM15.7 15.7 20.2 20.2"/></svg>"##,
    ),
    (
        "mac-more-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4.75 12A0.65 0.65 0 1 1 6.050000000000001 12A0.65 0.65 0 1 1 4.75 12ZM11.35 12A0.65 0.65 0 1 1 12.65 12A0.65 0.65 0 1 1 11.35 12ZM17.950000000000003 12A0.65 0.65 0 1 1 19.25 12A0.65 0.65 0 1 1 17.950000000000003 12Z"/></svg>"##,
    ),
    (
        "mac-queue-main-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3.5 6H20.5M3.5 12H11M3.5 18H9.5M17 11.4V20M13.5 16.7 17 20.2 20.5 16.7"/></svg>"##,
    ),
    (
        "mac-queue-sync-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M20.6 12A8.6 8.6 0 0 1 5.6 17.7M3.4 12A8.6 8.6 0 0 1 18.4 6.3M18.6 2.8V6.6H14.8M5.4 21.2V17.4H9.2"/></svg>"##,
    ),
    (
        "mac-folder_delete-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M5 18.6A9.2 9.2 0 1 1 19 18.6M12 13.4 16 9M11.5 13.6A0.5 0.5 0 1 1 12.5 13.6A0.5 0.5 0 1 1 11.5 13.6Z"/></svg>"##,
    ),
    (
        "mac-folder-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M2.8 7.6Q2.8 4 6.4 4H8.4Q9.8 4 10.7 5L11.6 6Q12.5 7 13.9 7H17.6Q21.2 7 21.2 10.6V16.4Q21.2 20 17.6 20H6.4Q2.8 20 2.8 16.4Z"/></svg>"##,
    ),
    (
        "mac-page_white-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M13.4 2.8H8.2Q4.8 2.8 4.8 6.2V17.8Q4.8 21.2 8.2 21.2H15.8Q19.2 21.2 19.2 17.8V8.6Q19.2 7.6 18.5 6.9L15.1 3.5Q14.4 2.8 13.4 2.8ZM13.6 3V6Q13.6 8.4 16 8.4H19"/></svg>"##,
    ),
    (
        "mac-computer-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M6.800000000000001 4.6H17.2A2.6 2.6 0 0 1 19.8 7.199999999999999V13.2A2.6 2.6 0 0 1 17.2 15.799999999999999H6.800000000000001A2.6 2.6 0 0 1 4.2 13.2V7.199999999999999A2.6 2.6 0 0 1 6.800000000000001 4.6ZM2.4 19.4H21.6"/></svg>"##,
    ),
    (
        "mac-network-workgroup-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M10.7 3H13.3A1.7 1.7 0 0 1 15 4.7V6.7A1.7 1.7 0 0 1 13.3 8.4H10.7A1.7 1.7 0 0 1 9 6.7V4.7A1.7 1.7 0 0 1 10.7 3ZM4.5 15.6H7.1000000000000005A1.7 1.7 0 0 1 8.8 17.3V19.3A1.7 1.7 0 0 1 7.1000000000000005 21.0H4.5A1.7 1.7 0 0 1 2.8 19.3V17.3A1.7 1.7 0 0 1 4.5 15.6ZM16.9 15.6H19.5A1.7 1.7 0 0 1 21.2 17.3V19.3A1.7 1.7 0 0 1 19.5 21.0H16.9A1.7 1.7 0 0 1 15.2 19.3V17.3A1.7 1.7 0 0 1 16.9 15.6ZM12 8.4V12M5.8 15.6V14.2Q5.8 12 8 12H16Q18.2 12 18.2 14.2V15.6"/></svg>"##,
    ),
    (
        "mac-queue-own-0-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M8 3H16A5 5 0 0 1 21 8V16A5 5 0 0 1 16 21H8A5 5 0 0 1 3 16V8A5 5 0 0 1 8 3ZM9.4 12A2.6 2.6 0 1 1 14.6 12A2.6 2.6 0 1 1 9.4 12Z"/></svg>"##,
    ),
    (
        "mac-queue-own-1-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M8 3H16A5 5 0 0 1 21 8V16A5 5 0 0 1 16 21H8A5 5 0 0 1 3 16V8A5 5 0 0 1 8 3ZM12 8.4 16 15H8Z"/></svg>"##,
    ),
    (
        "mac-queue-own-2-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M8 3H16A5 5 0 0 1 21 8V16A5 5 0 0 1 16 21H8A5 5 0 0 1 3 16V8A5 5 0 0 1 8 3ZM10.200000000000001 8.8H13.8A1.4 1.4 0 0 1 15.200000000000001 10.200000000000001V13.8A1.4 1.4 0 0 1 13.8 15.200000000000001H10.200000000000001A1.4 1.4 0 0 1 8.8 13.8V10.200000000000001A1.4 1.4 0 0 1 10.200000000000001 8.8Z"/></svg>"##,
    ),
    (
        "mac-queue-own-3-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M8 3H16A5 5 0 0 1 21 8V16A5 5 0 0 1 16 21H8A5 5 0 0 1 3 16V8A5 5 0 0 1 8 3ZM12 8V16M8 12H16"/></svg>"##,
    ),
    (
        "mac-queue-own-4-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M8 3H16A5 5 0 0 1 21 8V16A5 5 0 0 1 16 21H8A5 5 0 0 1 3 16V8A5 5 0 0 1 8 3ZM8.4 10H15.6M8.4 14H15.6"/></svg>"##,
    ),
    (
        "mac-queue-own-5-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M8 3H16A5 5 0 0 1 21 8V16A5 5 0 0 1 16 21H8A5 5 0 0 1 3 16V8A5 5 0 0 1 8 3ZM9 9 15 15M15 9 9 15"/></svg>"##,
    ),
    (
        "misc-up-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 19.5V4.8M5.8 11 12 4.8 18.2 11"/></svg>"##,
    ),
    (
        "misc-down-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4.5V19.2M5.8 13 12 19.2 18.2 13"/></svg>"##,
    ),
    (
        "misc-remove-symbolic.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#000000" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M6.2 6.2 17.8 17.8M17.8 6.2 6.2 17.8"/></svg>"##,
    ),
    (
        "st-complete.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#1b8437" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M2.6999999999999993 12A9.3 9.3 0 1 1 21.3 12A9.3 9.3 0 1 1 2.6999999999999993 12ZM7.9 12.4 10.7 15.2 16.2 9.4"/></svg>"##,
    ),
    (
        "st-downloading.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#0a6be8" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M2.6999999999999993 12A9.3 9.3 0 1 1 21.3 12A9.3 9.3 0 1 1 2.6999999999999993 12ZM12 7.3V16M8.3 12.5 12 16.2 15.7 12.5"/></svg>"##,
    ),
    (
        "st-paused.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#5c636b" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M2.6999999999999993 12A9.3 9.3 0 1 1 21.3 12A9.3 9.3 0 1 1 2.6999999999999993 12ZM9.7 8.9V15.1M14.3 8.9V15.1"/></svg>"##,
    ),
    (
        "st-queued.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#5c636b" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M2.6999999999999993 12A9.3 9.3 0 1 1 21.3 12A9.3 9.3 0 1 1 2.6999999999999993 12ZM12 7V12.2L15.3 14.3"/></svg>"##,
    ),
    (
        "st-error.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#d2281e" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M2.6999999999999993 12A9.3 9.3 0 1 1 21.3 12A9.3 9.3 0 1 1 2.6999999999999993 12ZM12 7.2V12.6M11.7 16.2A0.3 0.3 0 1 1 12.3 16.2A0.3 0.3 0 1 1 11.7 16.2Z"/></svg>"##,
    ),
    (
        "st-seeding.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#1b8437" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M2.6999999999999993 12A9.3 9.3 0 1 1 21.3 12A9.3 9.3 0 1 1 2.6999999999999993 12ZM12 16.7V8M8.3 11.5 12 7.8 15.7 11.5"/></svg>"##,
    ),
    (
        "st-checking.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22" fill="none" stroke="#0a6be8" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M20.6 12A8.6 8.6 0 0 1 5.6 17.7M3.4 12A8.6 8.6 0 0 1 18.4 6.3M18.6 2.8V6.6H14.8M5.4 21.2V17.4H9.2"/></svg>"##,
    ),
    (
        "misc-emblem-ok.svg",
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="1 1 22 22"><circle cx="12" cy="12" r="11" fill="#1b8437"/><path d="M7 12.4 10.6 16 17 8.8" fill="none" stroke="#ffffff" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
];
