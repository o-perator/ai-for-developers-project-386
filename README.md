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

Нужны Docker Compose и GNU Make. Зависимости устанавливаются внутри контейнеров.

```bash
git clone https://github.com/o-perator/ai-for-developers-project-386.git
cd ai-for-developers-project-386
make up
```

- Frontend: http://localhost:5173
- Backend health-check: http://localhost:3000/api/health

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

## Ограничения текущего каркаса

- Реальное создание типов встреч и бронирование будут добавляться последующими итерациями.
- Данные хранятся только в памяти процесса. После перезапуска backend созданные данные сбрасываются.
- Авторизации нет; страницы и операции владельца не защищены от доступа других посетителей.
- Для атомарной защиты от пересекающихся записей при нескольких процессах потребуется общее хранилище.

Подробные правила календаря и границы текущей итерации описаны в [`docs/spec.md`](docs/spec.md).

---

<details>
<summary>Автоматические тесты Хекслета</summary>

Тесты запускаются на каждый коммит. За запуск отвечает файл `.github/workflows/hexlet-check.yml` — не удаляйте и не переименовывайте ни его, ни репозиторий.

</details>

## О Хекслете

[Хекслет](https://ru.hexlet.io/) — школа программирования: авторские программы обучения с практикой, поддержкой наставников и реальными проектами, которые остаются в резюме. Этот репозиторий — один из таких проектов.
