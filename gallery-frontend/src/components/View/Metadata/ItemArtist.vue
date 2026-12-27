<template>
  <v-list-item>
    <v-list>
    <v-list-item-title :class="metadataTextClass">
      <v-avatar>
        <v-icon>mdi-tooltip</v-icon>
      </v-avatar>
      {{ props.title ?? '(Untitled)' }}
    </v-list-item-title>
    <v-list-item-subtitle :class="metadataTextClass">
      <v-avatar>
        <!-- maybe mdi-camera / mdi-face / mdi-ghost / mdi-account -->
        <v-icon>{{ props.artist ? 'mdi-palette' : 'mdi-ghost' }}</v-icon>
      </v-avatar>
      {{ props.artist ?? '-' }}
    </v-list-item-subtitle>
    </v-list>
  </v-list-item>
</template>

<script setup lang="ts">
import { useMetadataItemLayout } from './useMetadataItemLayout'

const props = defineProps<{
  artist: string | null,
  title: string | null
}>()

const { metadataTextClass } = useMetadataItemLayout()
</script>
