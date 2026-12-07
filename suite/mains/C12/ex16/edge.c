#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }

void ft_sorted_list_insert(t_list **begin, void *data, int (*cmp)());
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
static void show(t_list *h){ while (h){ printf("%s", (char *)h->data); h = h->next; if (h) printf(" "); } printf("\n"); }
int main(void){
    t_list *h = 0;
    ft_sorted_list_insert(&h, "b", cmp);
    ft_sorted_list_insert(&h, "b", cmp);
    ft_sorted_list_insert(&h, "a", cmp);
    ft_sorted_list_insert(&h, "c", cmp);
    show(h);
    fr(h);
    return 0;
}
