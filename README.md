# Календарь звонков


[![hexlet-check](https://github.com/o-perator/ai-for-developers-project-386/actions/workflows/hexlet-check.yml/badge.svg)](https://github.com/o-perator/ai-for-developers-project-386/actions)

Разработайте совместно с ИИ сервис для бронирования календаря

Учебный проект Хекслета: https://ru.hexlet.io/programs/ai-for-developers
Как это должно работать: https://files.hexlet.app/a/2ipc5m

## Стек

- Frontend: Svelte, TypeScript, Vite, shadcn-svelte
- Backend: Rust, Axum
- API-контракт: TypeSpec → OpenAPI 3.0
- Клиентский SDK: OpenAPI Generator (`typescript-fetch`)

## Установка

Нужны Docker Compose и GNU Make. Для локальной разработки зависимости устанавливаются внутри контейнеров.

```bash
git clone https://github.com/o-perator/ai-for-developers-project-386.git
cd ai-for-developers-project-386
make up
```

- Frontend: http://localhost:5173
- Backend health-check: http://localhost:3000/api/health

## Запуск production-образа

Корневой `Dockerfile` собирает frontend и backend в один образ. Backend отдаёт статические файлы и API с одного origin, поэтому для production не нужны отдельный frontend-сервис и база данных.

```bash
docker build -t calendar-booking .
docker run --rm -p 8080:8080 -e PORT=8080 calendar-booking
```

Откройте http://localhost:8080. Контейнер автоматически запускает приложение и слушает `0.0.0.0:$PORT`.

## Использование

Запустить приложение:

```bash
make up
```

Остановить контейнеры:

```bash
make down
```

Запустить все тесты и линтеры:

```bash
make check
```

Обновить OpenAPI-документ и клиентский SDK после изменения TypeSpec-контракта:

```bash
make generate
```

На первом запуске Docker скачает базовые образы и соберёт контейнеры.

## Деплой и Render MCP

В корневом `opencode.json` настроен Render MCP с API key из переменной `RENDER_API_KEY`. Создайте ключ в [настройках API Keys Render](https://dashboard.render.com/u/settings?add-api-key) с минимально необходимыми правами и задайте его в окружении, из которого запускается OpenCode. Не добавляйте ключ в `opencode.json`, README или Git.

Чтобы ввести ключ без отображения в терминале и передать его новому процессу OpenCode:

```bash
read -s -p "Render API key: " RENDER_API_KEY
printf '\n'
export RENDER_API_KEY
opencode service stop
opencode
```

Запускайте эту последовательность из корня проекта; затем проверьте подключение командой `opencode mcp list`.

OAuth Render для Codex использует предварительно зарегистрированный OAuth client ID; OpenCode пытается зарегистрировать клиент динамически, что Render не поддерживает. Поэтому для OpenCode используется API key через переменную окружения, а не OAuth.

После подключения Render MCP попросите агента создать веб-сервис из Dockerfile. Платформа передаёт приложению `PORT`; отдельные зависимости и база данных не требуются.

**Публичная ссылка:** https://calendar-booking-386-7xu2.onrender.com

## Хранение данных и ограничения

- Типы встреч и бронирования хранятся в памяти одного процесса и сбрасываются при перезапуске или пересоздании сервиса. Постоянного хранилища и резервных копий нет.
- Авторизации нет: страницы владельца и операции управления доступны посетителям. Не используйте приложение для хранения реальных персональных данных.
- Защита от пересечений работает атомарно внутри одного процесса. Для нескольких экземпляров потребуется общее транзакционное хранилище.

Подробные правила календаря описаны в [`docs/spec.md`](docs/spec.md).

---

<details>
<summary>Автоматические тесты Хекслета</summary>

Тесты запускаются на каждый коммит. За запуск отвечает файл `.github/workflows/hexlet-check.yml` — не удаляйте и не переименовывайте ни его, ни репозиторий.

</details>

## О Хекслете

[Хекслет](https://ru.hexlet.io/) — школа программирования: авторские программы обучения с практикой, поддержкой наставников и реальными проектами, которые остаются в резюме. Этот репозиторий — один из таких проектов.
