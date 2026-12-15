"""
Django settings for Karteikarten project.
"""

import os
from pathlib import Path

# Repo-Wurzel (data/, staticfiles/): config/ liegt unter src/, daher drei Ebenen hoch.
BASE_DIR = Path(__file__).resolve().parent.parent.parent

SECRET_KEY = os.environ.get(
    "SECRET_KEY", "django-insecure-dev-key-change-in-production"
)

DEBUG = os.environ.get("DEBUG", "True").lower() in ("true", "1", "yes")

ALLOWED_HOSTS = os.environ.get("ALLOWED_HOSTS", "localhost,127.0.0.1").split(",")

# CSRF settings for reverse proxy (HTTPS)
_csrf_origins = os.environ.get("CSRF_TRUSTED_ORIGINS", "")
CSRF_TRUSTED_ORIGINS = [
    origin.strip() for origin in _csrf_origins.split(",") if origin.strip()
]

# Proxy/Cloudflare settings - trust X-Forwarded-Proto header
SECURE_PROXY_SSL_HEADER = ("HTTP_X_FORWARDED_PROTO", "https")
USE_X_FORWARDED_HOST = True

INSTALLED_APPS = [
    "django.contrib.admin",
    "django.contrib.auth",
    "django.contrib.contenttypes",
    "django.contrib.sessions",
    "django.contrib.messages",
    "django.contrib.staticfiles",
    "karteikarten",
]

MIDDLEWARE = [
    "django.middleware.security.SecurityMiddleware",
    "whitenoise.middleware.WhiteNoiseMiddleware",
    "django.contrib.sessions.middleware.SessionMiddleware",
    "django.middleware.common.CommonMiddleware",
    "django.middleware.csrf.CsrfViewMiddleware",
    "django.contrib.auth.middleware.AuthenticationMiddleware",
    "karteikarten.middleware.PasswordChangeRequiredMiddleware",
    "django.contrib.messages.middleware.MessageMiddleware",
    "django.middleware.clickjacking.XFrameOptionsMiddleware",
]

ROOT_URLCONF = "config.urls"

TEMPLATES = [
    {
        "BACKEND": "django.template.backends.django.DjangoTemplates",
        "DIRS": [],
        "APP_DIRS": True,
        "OPTIONS": {
            "context_processors": [
                "django.template.context_processors.debug",
                "django.template.context_processors.request",
                "django.contrib.auth.context_processors.auth",
                "django.contrib.messages.context_processors.messages",
                "config.context_processors.version_context",
                "config.context_processors.navigation_context",
            ],
        },
    },
]

WSGI_APPLICATION = "config.wsgi.application"

DATABASES = {
    "default": {
        "ENGINE": "django.db.backends.sqlite3",
        "NAME": BASE_DIR / "data" / "db.sqlite3",
    }
}

LANGUAGE_CODE = "de-de"
TIME_ZONE = "Europe/Berlin"
USE_I18N = True
USE_TZ = True

STATIC_URL = "/static/"
STATIC_ROOT = BASE_DIR / "staticfiles"
# **`STATICFILES_STORAGE` gibt es nicht mehr.** Seit Django 4.2 veraltet, in
# 5.1 entfernt — und dieses Projekt laeuft auf 6.1. Die Zeile stand hier und
# las sich wie eine fertige Konfiguration; tatsaechlich gab es keine gehashten
# Dateinamen, keine Fern-Cache-Kopfzeilen, kein `staticfiles.json` und keine
# vorkomprimierten Varianten aus WhiteNoise.
#
# Erkennungsmerkmal: `collectstatic` meldete „130 static files copied" **ohne**
# den Zusatz „post-processed".
STORAGES = {
    "default": {"BACKEND": "django.core.files.storage.FileSystemStorage"},
    "staticfiles": {
        "BACKEND": "whitenoise.storage.CompressedManifestStaticFilesStorage"
    },
}

DEFAULT_AUTO_FIELD = "django.db.models.BigAutoField"

# Authentication
LOGIN_URL = "login"
LOGIN_REDIRECT_URL = "dashboard"
LOGOUT_REDIRECT_URL = "login"

# Ensure data directory exists
DATA_DIR = BASE_DIR / "data"
DATA_DIR.mkdir(exist_ok=True)

# =============================================================================
# Karteikarten Import Settings
# =============================================================================

# Directory for JSON files to import (scanned automatically)
KARTEIKARTEN_IMPORT_DIR = os.environ.get(
    "KARTEIKARTEN_IMPORT_DIR", str(BASE_DIR / "data" / "import")
)

# Directory for archived (imported) files
KARTEIKARTEN_ARCHIVE_DIR = os.environ.get(
    "KARTEIKARTEN_ARCHIVE_DIR", str(BASE_DIR / "data" / "archive")
)

# Ensure import/archive directories exist
Path(KARTEIKARTEN_IMPORT_DIR).mkdir(parents=True, exist_ok=True)
Path(KARTEIKARTEN_ARCHIVE_DIR).mkdir(parents=True, exist_ok=True)

# Logging
LOGGING = {
    "version": 1,
    "disable_existing_loggers": False,
    "formatters": {
        "verbose": {
            "format": "{levelname} {asctime} {module} {message}",
            "style": "{",
        },
    },
    "handlers": {
        "console": {
            "class": "logging.StreamHandler",
            "formatter": "verbose",
        },
    },
    "loggers": {
        "karteikarten": {
            "handlers": ["console"],
            "level": "INFO",
        },
    },
}
