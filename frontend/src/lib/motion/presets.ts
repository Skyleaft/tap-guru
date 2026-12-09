import { cubicOut } from 'svelte/easing';
import { Spring } from 'svelte/motion';
import type { FlipParams } from 'svelte/animate';
import type { FadeParams, FlyParams, ScaleParams, SlideParams } from 'svelte/transition';

export const flipPreset: FlipParams = {
	duration: 380,
	easing: cubicOut
};

export const flyRowPreset: FlyParams = {
	y: 14,
	duration: 280,
	easing: cubicOut
};

export const pageEnterPreset: FlyParams = {
	y: 12,
	duration: 240,
	delay: 80,
	easing: cubicOut
};

export const pageExitPreset: FadeParams = {
	duration: 140,
	easing: cubicOut
};

export const scaleModalPreset: ScaleParams = {
	start: 0.94,
	duration: 240,
	easing: cubicOut
};

export const slideTabPreset: SlideParams = {
	duration: 240,
	easing: cubicOut
};

export function createKpiSpring(initial = 0) {
	return new Spring(initial, {
		stiffness: 0.14,
		damping: 0.72
	});
}
