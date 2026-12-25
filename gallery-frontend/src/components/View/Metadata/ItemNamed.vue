<template>
  <v-list-item>
    <template #prepend>
      <v-avatar>
        <v-icon>mdi-tooltip</v-icon>
      </v-avatar>
    </template>
    <v-list-item-title :class="metadataTextClass">
      {{ props.named ?? '(Untitled)' }}
    </v-list-item-title>
  </v-list-item>
</template>

<script setup lang="ts">
import { useMetadataItemLayout } from './useMetadataItemLayout'

const props = defineProps<{
  named: string | null
}>()

const { metadataTextClass } = useMetadataItemLayout()
</script>
