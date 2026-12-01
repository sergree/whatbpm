"use strict";

const root = document.documentElement;
const lightMedia = matchMedia("(prefers-color-scheme: light)");
const isLight = () => (root.dataset.theme ? root.dataset.theme === "light" : lightMedia.matches);
const setScheme = () => {
    root.dataset.scheme = isLight() ? "light" : "dark";
    const toggle = document.querySelector(".theme-toggle");
    toggle?.setAttribute("aria-label", `Switch to ${isLight() ? "dark" : "light"} theme`);
};

setScheme();

document.querySelector(".theme-toggle")?.addEventListener("click", () => {
    root.dataset.theme = isLight() ? "dark" : "light";
    localStorage.setItem("theme", root.dataset.theme);
    setScheme();
});

const picker = document.querySelector(".picker");

if (picker) {
    const search = picker.querySelector(".picker-search");
    const links = [...picker.querySelectorAll(".picker-list a")];
    const empty = picker.querySelector(".picker-empty");
    const normalize = (text) => text.toLowerCase().replace(/[^a-z0-9]/g, "");
    const filter = (query) => {
        const needle = normalize(query);
        let visible = 0;

        for (const link of links) {
            link.parentElement.hidden = !normalize(link.textContent).includes(needle);
            if (!link.parentElement.hidden) {
                visible++;
            }
        }
        empty.hidden = visible > 0;
    };

    picker.addEventListener("toggle", () => {
        if (!picker.matches(":popover-open")) return;
        search.value = "";
        filter("");
        if (!matchMedia("(pointer: coarse)").matches) search.focus();
    });

    search.addEventListener("input", () => filter(search.value));

    search.addEventListener("keydown", (event) => {
        if (event.key !== "ArrowDown") return;
        event.preventDefault();
        links.find((link) => !link.parentElement.hidden)?.focus();
    });
}

const toast = document.querySelector(".toast");
let toastTimer;

const showToast = (message) => {
    clearTimeout(toastTimer);
    toast.textContent = message;
    toast.hidden = false;
    toastTimer = setTimeout(() => {
        toast.hidden = true;
    }, 2500);
};

for (const button of document.querySelectorAll(".share")) {
    button.addEventListener("click", async () => {
        const { shareTitle: title, shareText: text, shareUrl } = button.dataset;
        const url = new URL(shareUrl, location.href).href;

        if (navigator.share) {
            try {
                await navigator.share({ title, text, url });
                return;
            } catch (error) {
                if (error.name === "AbortError") return;
            }
        }

        try {
            await navigator.clipboard.writeText(url);
            showToast("Link copied");
        } catch {
            showToast(url);
        }
    });
}

const videoLink = document.querySelector(".video-link");

videoLink?.addEventListener("click", (event) => {
    event.preventDefault();
    const iframe = document.createElement("iframe");
    iframe.src = `https://www.youtube-nocookie.com/embed/${videoLink.dataset.video}?autoplay=1`;
    iframe.title = videoLink.dataset.title;
    iframe.allow = "accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share";
    iframe.allowFullscreen = true;
    videoLink.replaceWith(iframe);
});
