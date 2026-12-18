<script lang="ts">
  import { onMount } from 'svelte';
  import { Badge } from '$lib/components/ui/badge';
  import { Button } from '$lib/components/ui/button';
  import { meetingTypesApi } from '$lib/api/client';
  import type { MeetingType } from '$lib/api/generated/src';
  import {
    Card,
    CardContent,
    CardDescription,
    CardHeader,
    CardTitle,
  } from '$lib/components/ui/card';

  let meetingTypes = $state<MeetingType[]>([]);
  let isLoading = $state(true);
  let name = $state('');
  let description = $state('');
  let durationMinutes = $state(30);
  let errorMessage = $state('');

  onMount(() => {
    void loadMeetingTypes();
  });

  async function loadMeetingTypes() {
    try {
      meetingTypes = await meetingTypesApi.meetingTypesList();
    } catch {
      errorMessage = 'Не удалось загрузить типы встреч. Попробуйте обновить страницу.';
    } finally {
      isLoading = false;
    }
  }

  async function createMeetingType(event: SubmitEvent) {
    event.preventDefault();
    errorMessage = '';

    try {
      const createdMeetingType = await meetingTypesApi.meetingTypesCreate({
        createMeetingTypeRequest: {
          name,
          description,
          durationMinutes: Number(durationMinutes),
        },
      });
      meetingTypes = [...meetingTypes, createdMeetingType];
      name = '';
      description = '';
      durationMinutes = 30;
    } catch {
      errorMessage = 'Не удалось создать тип встречи. Проверьте данные и попробуйте ещё раз.';
    }
  }
</script>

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
        <Badge variant="outline">{meetingTypes.length} типов</Badge>
      </div>
      <CardDescription>Название, описание и длительность каждой встречи.</CardDescription>
    </CardHeader>
    <CardContent>
      {#if isLoading}
        <p class="empty-state" role="status">Загружаем типы встреч…</p>
      {:else if meetingTypes.length === 0}
        <p class="empty-state" role="status">
          Типов встреч пока нет. Создайте первый, чтобы он появился в каталоге гостя.
        </p>
      {:else}
        <ul class="meeting-type-list" aria-label="Созданные типы встреч">
          {#each meetingTypes as meetingType (meetingType.id)}
            <li class="meeting-type-item">
              <h3>{meetingType.name}</h3>
              <p>{meetingType.description}</p>
              <span>{meetingType.durationMinutes} мин.</span>
            </li>
          {/each}
        </ul>
      {/if}

      <form class="meeting-type-form" onsubmit={createMeetingType}>
        <label>
          Название
          <input bind:value={name} name="name" required />
        </label>
        <label>
          Описание
          <textarea bind:value={description} name="description" required rows="3"></textarea>
        </label>
        <label>
          Длительность (минуты)
          <input
            bind:value={durationMinutes}
            name="durationMinutes"
            type="number"
            min="1"
            step="1"
            required
          />
        </label>
        {#if errorMessage}
          <p class="form-error" role="alert">{errorMessage}</p>
        {/if}
        <Button type="submit" disabled={isLoading}>Создать тип встречи</Button>
      </form>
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
      <CardDescription>Все будущие записи в одном хронологическом списке.</CardDescription>
    </CardHeader>
    <CardContent>
      <p class="empty-state">Новые записи будут отображаться здесь.</p>
    </CardContent>
  </Card>
</section>
