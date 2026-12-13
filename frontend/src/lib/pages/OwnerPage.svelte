<script lang="ts">
  import { Badge } from '$lib/components/ui/badge';
  import { Button } from '$lib/components/ui/button';
  import {
    Card,
    CardContent,
    CardDescription,
    CardHeader,
    CardTitle,
  } from '$lib/components/ui/card';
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
        <Badge variant="outline">0 типов</Badge>
      </div>
      <CardDescription>Название, описание и длительность каждой встречи.</CardDescription>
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
      <CardDescription>Все будущие записи в одном хронологическом списке.</CardDescription>
    </CardHeader>
    <CardContent>
      <p class="empty-state">Новые записи будут отображаться здесь.</p>
    </CardContent>
  </Card>
</section>
