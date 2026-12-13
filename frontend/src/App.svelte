<script lang="ts">
  import { onMount } from 'svelte';
  import { Badge } from '$lib/components/ui/badge';
  import { Button } from '$lib/components/ui/button';
  import { api } from '$lib/api/client';
  import BookingPage from '$lib/pages/BookingPage.svelte';
  import HomePage from '$lib/pages/HomePage.svelte';
  import OwnerPage from '$lib/pages/OwnerPage.svelte';
  import { resolveRoute, routes } from '$lib/routing';
  import './application.css';

  type ApiStatus = 'checking' | 'online' | 'offline';

  const route = resolveRoute(window.location.pathname);
  const pageTitle = {
    home: 'Встречи — календарь для записи',
    booking: 'Запись на встречу — Встречи',
    owner: 'Календарь владельца — Встречи',
    notFound: 'Страница не найдена — Встречи',
  }[route];

  let apiStatus: ApiStatus = $state('checking');

  const statusLabel: Record<ApiStatus, string> = {
    checking: 'Проверяем API',
    online: 'API доступен',
    offline: 'API недоступен',
  };

  onMount(() => {
    void api.health()
      .then((response) => {
        apiStatus = response.status === 'ok' ? 'online' : 'offline';
      })
      .catch(() => {
        apiStatus = 'offline';
      });
  });
</script>

<svelte:head>
  <title>{pageTitle}</title>
  <meta
    name="description"
    content="Учебный проект для бронирования встреч по свободным слотам."
  />
</svelte:head>

<div class="app-shell">
  <header class="topbar">
    <a class="brand" href={routes.home} aria-label="Календарь встреч — главная">
      <span class="brand-mark" aria-hidden="true">в</span>
      <span>встречи</span>
    </a>

    <nav class="main-nav" aria-label="Основная навигация">
      <Button
        href={routes.booking}
        variant={route === 'booking' ? 'secondary' : 'ghost'}
        aria-current={route === 'booking' ? 'page' : undefined}
      >
        Запись
      </Button>
      <Button
        href={routes.owner}
        variant={route === 'owner' ? 'secondary' : 'ghost'}
        aria-current={route === 'owner' ? 'page' : undefined}
      >
        Календарь владельца
      </Button>
    </nav>

    <Badge variant={apiStatus === 'online' ? 'secondary' : 'outline'}>
      <span class:status-dot-online={apiStatus === 'online'} class="status-dot"></span>
      {statusLabel[apiStatus]}
    </Badge>
  </header>

  <main>
    {#if route === 'home'}
      <HomePage />
    {:else if route === 'booking'}
      <BookingPage />
    {:else if route === 'owner'}
      <OwnerPage />
    {:else}
      <section class="not-found-page">
        <p class="eyebrow">404</p>
        <h1>Страница не найдена</h1>
        <p class="intro-copy">Проверьте адрес или вернитесь на главную.</p>
        <Button href={routes.home}>На главную</Button>
      </section>
    {/if}
  </main>

  <footer class="footer">
    <span>Учебный проект · Календарь бронирования встреч</span>
    <span>Europe/Moscow · UTC+03:00</span>
  </footer>
</div>
