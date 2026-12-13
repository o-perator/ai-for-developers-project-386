<script lang="ts">
  import { onMount } from 'svelte';
  import { Badge } from '$lib/components/ui/badge';
  import { Button } from '$lib/components/ui/button';
  import {
    Card,
    CardContent,
    CardDescription,
    CardHeader,
    CardTitle,
  } from '$lib/components/ui/card';
  import { api } from '$lib/api/client';
  import './application.css';

  type ApiStatus = 'checking' | 'online' | 'offline';
  type View = 'guest' | 'owner';

  let apiStatus: ApiStatus = $state('checking');
  let activeView: View = $state('guest');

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
  <title>Встречи — календарь для записи</title>
  <meta
    name="description"
    content="Учебный проект для бронирования встреч по свободным слотам."
  />
</svelte:head>

<div class="app-shell">
  <header class="topbar">
    <a class="brand" href="/" aria-label="Календарь встреч — главная">
      <span class="brand-mark" aria-hidden="true">в</span>
      <span>встречи</span>
    </a>

    <nav class="main-nav" aria-label="Основная навигация">
      <Button
        variant={activeView === 'guest' ? 'secondary' : 'ghost'}
        onclick={() => (activeView = 'guest')}
      >
        Запись
      </Button>
      <Button
        variant={activeView === 'owner' ? 'secondary' : 'ghost'}
        onclick={() => (activeView = 'owner')}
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
    {#if activeView === 'guest'}
      <section class="intro">
        <p class="eyebrow">ПРОСТО ВЫБРАТЬ ВРЕМЯ</p>
        <h1>Встречи, которые вписываются в ваш день.</h1>
        <p class="intro-copy">
          Выберите подходящий формат, найдите свободное время и подтвердите запись.
        </p>
      </section>

      <section class="content-grid" aria-label="Запись на встречу">
        <Card class="feature-card">
          <CardHeader>
            <p class="card-eyebrow">ДЛЯ ГОСТЯ</p>
            <CardTitle>Записаться на встречу</CardTitle>
            <CardDescription>
              Каталог типов встреч и выбор времени появятся в следующих итерациях.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <div class="step-list">
              <div class="step">
                <span class="step-number">01</span>
                <div>
                  <strong>Выберите формат</strong>
                  <p>У каждого типа встречи будет своя длительность.</p>
                </div>
              </div>
              <div class="step">
                <span class="step-number">02</span>
                <div>
                  <strong>Найдите свободное время</strong>
                  <p>Покажем доступные начала на ближайшие 14 дней.</p>
                </div>
              </div>
              <div class="step">
                <span class="step-number">03</span>
                <div>
                  <strong>Оставьте контакты</strong>
                  <p>Для записи понадобятся имя и email.</p>
                </div>
              </div>
            </div>
          </CardContent>
        </Card>

        <Card class="side-card">
          <CardHeader>
            <p class="card-eyebrow">РАСПИСАНИЕ</p>
            <CardTitle>Свободное время</CardTitle>
            <CardDescription>
              Календарь будет учитывать длительность встречи и уже занятые интервалы.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <div class="availability-note">
              <span class="availability-icon" aria-hidden="true">✓</span>
              <p>Часовой пояс владельца — Europe/Moscow</p>
            </div>
            <Button class="full-width" disabled>
              Выбрать встречу
            </Button>
          </CardContent>
        </Card>
      </section>
    {:else}
      <section class="intro owner-intro">
        <p class="eyebrow">ПАНЕЛЬ ВЛАДЕЛЬЦА</p>
        <h1>Ваш календарь встреч.</h1>
        <p class="intro-copy">
          Управляйте типами встреч и следите за предстоящими записями.
        </p>
      </section>

      <div class="notice" role="note">
        В учебной версии панель не защищена авторизацией и доступна всем посетителям.
      </div>

      <section class="content-grid owner-grid" aria-label="Управление календарём">
        <Card>
          <CardHeader>
            <div class="card-heading">
              <div>
                <p class="card-eyebrow">ФОРМАТЫ</p>
                <CardTitle>Типы встреч</CardTitle>
              </div>
              <Badge variant="outline">0 типов</Badge>
            </div>
            <CardDescription>
              Название, описание и длительность каждой встречи.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <p class="empty-state">Здесь появятся созданные типы встреч.</p>
            <Button disabled>Создать тип встречи</Button>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <div class="card-heading">
              <div>
                <p class="card-eyebrow">РАСПИСАНИЕ</p>
                <CardTitle>Предстоящие встречи</CardTitle>
              </div>
              <Badge variant="outline">0 записей</Badge>
            </div>
            <CardDescription>
              Все будущие записи в одном хронологическом списке.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <p class="empty-state">Новые записи будут отображаться здесь.</p>
          </CardContent>
        </Card>
      </section>
    {/if}
  </main>

  <footer class="footer">
    <span>Учебный проект · Календарь бронирования встреч</span>
    <span>Europe/Moscow · UTC+03:00</span>
  </footer>
</div>
